//! Word, Excel, CSV et PDF : lus par les agents, affichés et réécrits par les éditeurs. Portage de `files.py`.
//! La première réécriture garde l'original dans `.originaux`.

use crate::{error::{refused, Result}, files::{self, Files}};
use calamine::{Data, Reader};
use quick_xml::events::Event;
use regex::Regex;
use serde_json::{json, Value};
use std::{fs, io::{Read, Write}, path::Path};

fn broken(what: &str, e: impl std::fmt::Display) -> crate::error::Error {
    refused(format!("{what} illisible : {e}"))
}

fn parse_csv(text: &str) -> Result<Vec<Vec<String>>> {
    let head = text.split('\n').next().unwrap_or_default();
    let sep = if head.matches(';').count() > head.matches(',').count() { b';' } else { b',' };
    let mut reader = csv::ReaderBuilder::new().has_headers(false).flexible(true).delimiter(sep).from_reader(text.as_bytes());
    reader.records().map(|r| Ok(r.map_err(|e| broken("CSV", e))?.iter().map(str::to_string).collect())).collect()
}

fn cell(v: &Data) -> String {
    match v {
        Data::Empty => String::new(),
        Data::Float(f) if f.fract() == 0.0 => format!("{f:.0}"),
        Data::DateTime(d) => d.as_datetime().map_or_else(|| d.to_string(), |d| d.date().to_string()),
        Data::DateTimeIso(s) => s.chars().take(10).collect(),
        Data::Bool(b) => if *b { "True".into() } else { "False".into() },
        other => other.to_string(),
    }
}

/// La formule à écrire dans Excel (noms anglais, virgules), ou None si elle pourrait faire sortir des données
/// (appel réseau, lien, autre programme, autre classeur) : elle reste alors du texte.
fn formula(typed: &str) -> Option<String> {
    let body = typed.strip_prefix('=')?;
    let mut out = String::from("=");
    let (mut quoted, mut word) = (false, String::new());
    for ch in body.chars().chain(std::iter::once('\0')) {
        if !quoted && (ch.is_alphanumeric() || ch == '.' || ch == '_') {
            word.push(ch);
            continue;
        }
        if ch == '(' {
            let name = word.to_uppercase();
            let english = match name.as_str() {
                "SOMME" => "SUM", "MOYENNE" => "AVERAGE", "NB" => "COUNT", "NBVAL" => "COUNTA", "SI" => "IF", "ARRONDI" => "ROUND",
                other => other,
            };
            if ["WEBSERVICE", "HYPERLINK", "IMPORTDATA", "IMPORTXML", "IMPORTHTML", "IMPORTFEED", "IMPORTRANGE", "RTD", "DDE", "CALL", "REGISTER", "REGISTER.ID", "EXEC", "FILTERXML", "IMAGE"].contains(&english.trim_start_matches("_XLFN.")) {
                return None;
            }
            out.push_str(english);
        } else {
            out.push_str(&word);
        }
        word.clear();
        match ch {
            '\0' => {}
            '"' => {
                quoted = !quoted;
                out.push(ch);
            }
            '|' | '[' if !quoted => return None,
            ';' if !quoted => out.push(','),
            other => out.push(other),
        }
    }
    (out.len() > 1).then_some(out)
}

pub fn read_table(full: &Path) -> Result<Vec<Value>> {
    let ext = full.extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default();
    if ext == "csv" {
        let text = fs::read_to_string(full)?;
        return Ok(vec![json!({ "name": "Feuille 1", "rows": parse_csv(text.trim_start_matches('\u{feff}'))? })]);
    }
    let mut book = calamine::open_workbook_auto(full).map_err(|e| broken("Classeur", e))?;
    let mut out = Vec::new();
    for name in book.sheet_names() {
        let range = book.worksheet_range(&name).map_err(|e| broken("Classeur", e))?;
        let (top, left) = range.start().unwrap_or((0, 0));
        // Les lignes et colonnes vides du début gardent leur place.
        let mut rows: Vec<Vec<String>> = vec![Vec::new(); top as usize];
        rows.extend(range.rows().map(|r| std::iter::repeat_n(String::new(), left as usize).chain(r.iter().map(cell)).collect()));
        // Les formules reviennent telles quelles : sinon un enregistrement les remplacerait par leur résultat.
        if let Ok(formulas) = book.worksheet_formula(&name) {
            let (row0, col0) = formulas.start().unwrap_or((0, 0));
            for (r, c, f) in formulas.used_cells().filter(|(_, _, f)| !f.is_empty()) {
                let (r, c) = (row0 as usize + r, col0 as usize + c);
                if rows.len() <= r {
                    rows.resize(r + 1, Vec::new());
                }
                if rows[r].len() <= c {
                    rows[r].resize(c + 1, String::new());
                }
                rows[r][c] = format!("={f}");
            }
        }
        out.push(json!({ "name": name, "rows": rows }));
    }
    Ok(out)
}

fn keep_original(folder: &Path, p: &str) -> Result<()> {
    let (full, copy) = (files::inside(folder, p)?, folder.join(".originaux").join(p));
    if full.exists() && !copy.exists() {
        if let Some(parent) = copy.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::copy(full, copy)?;
    }
    Ok(())
}

pub fn write_table(files: &Files, folder: &Path, p: &str, sheets: &[(String, Vec<Vec<String>>)]) -> Result<()> {
    if p.to_lowercase().ends_with(".csv") {
        let mut writer = csv::WriterBuilder::new().flexible(true).from_writer(Vec::new());
        for row in sheets.first().map(|s| s.1.as_slice()).unwrap_or_default() {
            writer.write_record(row).map_err(|e| broken("CSV", e))?;
        }
        let bytes = writer.into_inner().map_err(|e| broken("CSV", e))?;
        return files.save(folder, p, &bytes);
    }
    let number = Regex::new(r"^-?(0|[1-9]\d*)(\.\d+)?$").expect("expression fixe");
    let forbidden = Regex::new(r"[\\/?*\[\]:]").expect("expression fixe");
    let failed = |e: rust_xlsxwriter::XlsxError| broken("Classeur", e);
    let mut book = rust_xlsxwriter::Workbook::new();
    let empty = [("Feuille".to_string(), Vec::new())];
    for (name, rows) in if sheets.is_empty() { &empty[..] } else { sheets } {
        let name: String = forbidden.replace_all(name, " ").chars().take(31).collect();
        let sheet = book.add_worksheet().set_name(if name.is_empty() { "Feuille" } else { &name }).map_err(failed)?;
        for (r, row) in rows.iter().enumerate() {
            for (c, v) in row.iter().enumerate().filter(|(_, v)| !v.is_empty()) {
                let (r, c) = (r as u32, u16::try_from(c).map_err(|_| refused("Trop de colonnes"))?);
                match v.parse::<f64>() {
                    Ok(n) if number.is_match(v) && v.len() < 15 => sheet.write_number(r, c, n).map_err(failed)?,
                    _ => match formula(v) {
                        Some(f) => sheet.write_formula(r, c, f.as_str()).map_err(failed)?,
                        None => sheet.write_string(r, c, v).map_err(failed)?,
                    },
                };
            }
        }
    }
    let bytes = book.save_to_buffer().map_err(failed)?;
    keep_original(folder, p)?;
    files.save(folder, p, &bytes)
}

fn escape(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

fn document_xml(full: &Path) -> Result<String> {
    let mut archive = zip::ZipArchive::new(fs::File::open(full)?).map_err(|e| broken("Document Word", e))?;
    let entry = archive.by_name("word/document.xml").map_err(|e| broken("Document Word", e))?;
    let mut xml = String::new();
    entry.take(30_000_000).read_to_string(&mut xml).map_err(|e| broken("Document Word", e))?;
    Ok(xml)
}

/// Un paragraphe lu : son style, s'il est dans une liste, son HTML et son texte.
#[derive(Default)]
struct Paragraph {
    style: String,
    listed: bool,
    html: String,
    text: String,
}

/// Titres, paragraphes, gras, italique, souligné, listes et tableaux. Les images ne sont pas reprises.
fn docx(full: &Path) -> Result<(String, String)> {
    let xml = document_xml(full)?;
    let mut reader = quick_xml::Reader::from_str(&xml);
    let (mut html, mut text) = (String::new(), String::new());
    let mut p = Paragraph::default();
    let (mut bold, mut italic, mut under, mut in_text, mut in_run_props) = (false, false, false, false, false);
    let (mut listing, mut run) = (false, String::new());
    loop {
        let event = reader.read_event().map_err(|e| broken("Document Word", e))?;
        let empty = matches!(event, Event::Empty(_));
        match &event {
            Event::Start(e) | Event::Empty(e) => {
                let value = e.attributes().flatten().find(|a| a.key.local_name().as_ref() == "val").map(|a| a.value.to_string());
                let on = !matches!(value.as_deref(), Some("0" | "false" | "none"));
                match e.local_name().as_ref() {
                    "p" => p = Paragraph::default(),
                    "pStyle" => p.style = value.unwrap_or_default(),
                    "numPr" => p.listed = true,
                    "rPr" => in_run_props = !empty,
                    "b" if in_run_props => bold = on,
                    "i" if in_run_props => italic = on,
                    "u" if in_run_props => under = on,
                    "r" => (bold, italic, under) = (false, false, false),
                    "t" => in_text = !empty,
                    "tab" => run.push('\t'),
                    "br" => run.push('\n'),
                    "tbl" => {
                        if std::mem::take(&mut listing) {
                            html.push_str("</ul>");
                        }
                        html.push_str("<table>");
                    }
                    "tr" => html.push_str("<tr>"),
                    "tc" => html.push_str("<td>"),
                    _ => {}
                }
            }
            Event::Text(t) if in_text => run.push_str(t),
            Event::GeneralRef(r) if in_text => {
                match &**r {
                    "amp" => run.push('&'), "lt" => run.push('<'), "gt" => run.push('>'), "quot" => run.push('"'), "apos" => run.push('\''),
                    other => {
                        if let Some(c) = r.resolve_char_ref().ok().flatten() {
                            run.push(c);
                        } else {
                            run.push_str(other);
                        }
                    }
                }
            }
            Event::End(e) => match e.local_name().as_ref() {
                "t" => in_text = false,
                "rPr" => in_run_props = false,
                "r" => {
                    let mut piece = escape(&run).replace('\n', "<br />");
                    for (set, tag) in [(under, "u"), (italic, "em"), (bold, "strong")] {
                        if set && !piece.is_empty() {
                            piece = format!("<{tag}>{piece}</{tag}>");
                        }
                    }
                    p.html.push_str(&piece);
                    p.text.push_str(&std::mem::take(&mut run));
                }
                "p" => {
                    let style = p.style.to_lowercase();
                    let level = ["heading", "titre"].iter().find_map(|k| style.strip_prefix(k)).and_then(|n| n.parse::<u8>().ok()).map(|n| n.clamp(1, 6)).or((style == "title" || style == "titre").then_some(1));
                    let item = p.listed || style.starts_with("list");
                    if item != listing {
                        html.push_str(if item { "<ul>" } else { "</ul>" });
                        listing = item;
                    }
                    if !p.html.is_empty() {
                        let tag = level.map_or_else(|| if item { "li".into() } else { "p".to_string() }, |n| format!("h{n}"));
                        html.push_str(&format!("<{tag}>{}</{tag}>", p.html));
                    }
                    text.push_str(&p.text);
                    text.push_str("\n\n");
                    p = Paragraph::default();
                }
                "tc" => html.push_str("</td>"),
                "tr" => html.push_str("</tr>"),
                "tbl" => html.push_str("</table>"),
                _ => {}
            },
            Event::Eof => break,
            _ => {}
        }
    }
    if listing {
        html.push_str("</ul>");
    }
    Ok((html, text))
}

pub fn docx_html(full: &Path) -> Result<String> {
    Ok(docx(full)?.0)
}

#[derive(Clone, Copy, Default)]
struct Look {
    bold: bool,
    italic: bool,
    under: bool,
}

#[derive(Default)]
struct Body {
    xml: String,
    runs: String,
}

impl Body {
    fn run(&mut self, text: &str, look: Look) {
        let flags = format!("{}{}{}", if look.bold { "<w:b/>" } else { "" }, if look.italic { "<w:i/>" } else { "" }, if look.under { "<w:u w:val=\"single\"/>" } else { "" });
        self.runs.push_str(&format!("<w:r><w:rPr>{flags}</w:rPr><w:t xml:space=\"preserve\">{}</w:t></w:r>", escape(text)));
    }

    fn close(&mut self, style: &str, list: u8) {
        if self.runs.is_empty() {
            return;
        }
        let mut props = if style.is_empty() { String::new() } else { format!("<w:pStyle w:val=\"{style}\"/>") };
        if list > 0 {
            props.push_str(&format!("<w:numPr><w:ilvl w:val=\"0\"/><w:numId w:val=\"{list}\"/></w:numPr>"));
        }
        self.xml.push_str(&format!("<w:p><w:pPr>{props}</w:pPr>{}</w:p>", std::mem::take(&mut self.runs)));
    }

    /// Parcourt le HTML de l'éditeur. Aucune image distante n'est téléchargée.
    fn walk(&mut self, node: scraper::ElementRef, look: Look, style: &str, list: u8) {
        for child in node.children() {
            if let Some(text) = child.value().as_text() {
                let text = text.replace(['\n', '\r', '\t'], " ");
                if !text.trim().is_empty() || !self.runs.is_empty() {
                    self.run(&text, look);
                }
                continue;
            }
            let Some(e) = scraper::ElementRef::wrap(child) else { continue };
            let mut inner = look;
            match e.value().name() {
                "strong" | "b" => inner.bold = true,
                "em" | "i" => inner.italic = true,
                "u" => inner.under = true,
                "br" => self.runs.push_str("<w:r><w:br/></w:r>"),
                "script" | "style" | "img" => continue,
                _ => {}
            }
            match e.value().name() {
                name @ ("p" | "div" | "h1" | "h2" | "h3" | "h4" | "h5" | "h6" | "blockquote" | "pre") => {
                    self.close(style, list);
                    let own = name.strip_prefix('h').map(|n| format!("Heading{n}"));
                    let own = own.as_deref().unwrap_or(style);
                    self.walk(e, inner, own, list);
                    self.close(own, list);
                }
                name @ ("ul" | "ol") => {
                    self.close(style, list);
                    self.walk(e, inner, style, if name == "ul" { 1 } else { 2 });
                }
                "li" => {
                    self.close(style, list);
                    self.walk(e, inner, style, list.max(1));
                    self.close(style, list.max(1));
                }
                "table" => {
                    self.close(style, list);
                    let border = "w:val=\"single\" w:sz=\"4\" w:color=\"999999\"";
                    self.xml.push_str(&format!("<w:tbl><w:tblPr><w:tblW w:w=\"5000\" w:type=\"pct\"/><w:tblBorders><w:top {border}/><w:left {border}/><w:bottom {border}/><w:right {border}/><w:insideH {border}/><w:insideV {border}/></w:tblBorders></w:tblPr>"));
                    let rows = scraper::Selector::parse("tr").expect("sélecteur fixe");
                    let cells = scraper::Selector::parse("td,th").expect("sélecteur fixe");
                    for row in e.select(&rows) {
                        self.xml.push_str("<w:tr>");
                        for c in row.select(&cells) {
                            self.xml.push_str("<w:tc>");
                            let before = self.xml.len();
                            self.walk(c, Look { bold: c.value().name() == "th", ..inner }, "", 0);
                            self.close("", 0);
                            if self.xml.len() == before {
                                self.xml.push_str("<w:p/>"); // une cellule contient toujours un paragraphe
                            }
                            self.xml.push_str("</w:tc>");
                        }
                        self.xml.push_str("</w:tr>");
                    }
                    self.xml.push_str("</w:tbl>");
                }
                _ => self.walk(e, inner, style, list),
            }
        }
    }
}

const W: &str = "http://schemas.openxmlformats.org/wordprocessingml/2006/main";

pub fn write_docx(files: &Files, folder: &Path, p: &str, html: &str) -> Result<()> {
    let mut body = Body::default();
    body.walk(scraper::Html::parse_fragment(html).root_element(), Look::default(), "", 0);
    body.close("", 0);
    let heading = |n: u8, size: u8| format!("<w:style w:type=\"paragraph\" w:styleId=\"Heading{n}\"><w:name w:val=\"heading {n}\"/><w:pPr><w:outlineLvl w:val=\"{}\"/></w:pPr><w:rPr><w:b/><w:sz w:val=\"{size}\"/></w:rPr></w:style>", n - 1);
    let styles = format!("<w:styles xmlns:w=\"{W}\">{}</w:styles>", [(1, 36), (2, 30), (3, 26), (4, 24), (5, 22), (6, 22)].map(|(n, s)| heading(n, s)).join(""));
    let level = |id: u8, format: &str, mark: &str| format!("<w:abstractNum w:abstractNumId=\"{id}\"><w:lvl w:ilvl=\"0\"><w:start w:val=\"1\"/><w:numFmt w:val=\"{format}\"/><w:lvlText w:val=\"{mark}\"/><w:pPr><w:ind w:left=\"720\" w:hanging=\"360\"/></w:pPr></w:lvl></w:abstractNum>");
    let numbering = format!("<w:numbering xmlns:w=\"{W}\">{}{}<w:num w:numId=\"1\"><w:abstractNumId w:val=\"1\"/></w:num><w:num w:numId=\"2\"><w:abstractNumId w:val=\"2\"/></w:num></w:numbering>", level(1, "bullet", "•"), level(2, "decimal", "%1."));
    let package = "application/vnd.openxmlformats-officedocument.wordprocessingml";
    let relation = "http://schemas.openxmlformats.org/officeDocument/2006/relationships";
    let parts = [
        ("[Content_Types].xml", format!("<Types xmlns=\"http://schemas.openxmlformats.org/package/2006/content-types\"><Default Extension=\"rels\" ContentType=\"application/vnd.openxmlformats-package.relationships+xml\"/><Default Extension=\"xml\" ContentType=\"application/xml\"/><Override PartName=\"/word/document.xml\" ContentType=\"{package}.document.main+xml\"/><Override PartName=\"/word/styles.xml\" ContentType=\"{package}.styles+xml\"/><Override PartName=\"/word/numbering.xml\" ContentType=\"{package}.numbering+xml\"/></Types>")),
        ("_rels/.rels", format!("<Relationships xmlns=\"http://schemas.openxmlformats.org/package/2006/relationships\"><Relationship Id=\"rId1\" Type=\"{relation}/officeDocument\" Target=\"word/document.xml\"/></Relationships>")),
        ("word/_rels/document.xml.rels", format!("<Relationships xmlns=\"http://schemas.openxmlformats.org/package/2006/relationships\"><Relationship Id=\"rId1\" Type=\"{relation}/styles\" Target=\"styles.xml\"/><Relationship Id=\"rId2\" Type=\"{relation}/numbering\" Target=\"numbering.xml\"/></Relationships>")),
        ("word/styles.xml", styles),
        ("word/numbering.xml", numbering),
        ("word/document.xml", format!("<w:document xmlns:w=\"{W}\"><w:body>{}<w:sectPr/></w:body></w:document>", body.xml)),
    ];
    let mut archive = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    let failed = |e: zip::result::ZipError| broken("Document Word", e);
    for (name, content) in parts {
        archive.start_file(name, zip::write::SimpleFileOptions::default()).map_err(failed)?;
        archive.write_all(content.as_bytes())?;
    }
    let bytes = archive.finish().map_err(failed)?.into_inner();
    keep_original(folder, p)?;
    files.save(folder, p, &bytes)
}

/// Texte lisible par un agent, y compris PDF, Word et Excel.
/// Les diapositives d'un PowerPoint, dans l'ordre : leurs paragraphes et leurs images.
pub fn slides(full: &Path) -> Result<Vec<Value>> {
    let mut archive = zip::ZipArchive::new(fs::File::open(full)?).map_err(|e| broken("Présentation", e))?;
    let mut read = |name: &str| -> Option<Vec<u8>> {
        let entry = archive.by_name(name).ok()?;
        let mut data = Vec::new();
        std::io::Read::read_to_end(&mut std::io::Read::take(entry, 5_000_000), &mut data).ok()?;
        Some(data)
    };
    let paragraph = Regex::new(r"(?s)<a:p[ >].*?</a:p>").expect("expression fixe");
    let run = Regex::new(r"(?s)<a:t>(.*?)</a:t>").expect("expression fixe");
    let image = Regex::new(r#"Target="\.\./media/([^"/]+\.(?i:png|jpe?g|gif))""#).expect("expression fixe");
    let entities = |s: &str| s.replace("&lt;", "<").replace("&gt;", ">").replace("&quot;", "\"").replace("&apos;", "'").replace("&amp;", "&");
    let (mut out, mut weight) = (Vec::new(), 0usize);
    for n in 1..=300 {
        let Some(xml) = read(&format!("ppt/slides/slide{n}.xml")) else { break };
        let xml = String::from_utf8_lossy(&xml).into_owned();
        let lines: Vec<String> = paragraph.find_iter(&xml).map(|p| entities(&run.captures_iter(p.as_str()).map(|c| c[1].to_string()).collect::<String>())).filter(|l| !l.trim().is_empty()).collect();
        let links = read(&format!("ppt/slides/_rels/slide{n}.xml.rels")).map(|r| String::from_utf8_lossy(&r).into_owned()).unwrap_or_default();
        let mut images = Vec::new();
        for found in image.captures_iter(&links) {
            let Some(data) = read(&format!("ppt/media/{}", &found[1])) else { continue };
            weight += data.len();
            if weight > 12_000_000 {
                break;
            }
            let kind = match found[1].rsplit('.').next().unwrap_or_default().to_lowercase().as_str() {
                "png" => "png",
                "gif" => "gif",
                _ => "jpeg",
            };
            images.push(format!("data:image/{kind};base64,{}", base64::Engine::encode(&base64::engine::general_purpose::STANDARD, &data)));
        }
        out.push(json!({ "lines": lines, "images": images }));
    }
    if out.is_empty() {
        return Err(refused("Aucune diapositive lisible dans ce fichier"));
    }
    Ok(out)
}

/// Un PDF imprimé par Chrome ou Edge (dont ceux d'ADÈS) : ses caractères sont lus tels quels. Deviner les
/// espaces d'après leur position, comme pour les autres PDF, donne sous macOS et Linux « D ev is » pour « Devis ».
fn printed(full: &Path) -> Option<String> {
    std::panic::catch_unwind(|| {
        let doc = lopdf::Document::load(full).ok()?;
        if !crate::papers::printed_by_chrome(&doc) {
            return None;
        }
        let pages: Vec<u32> = doc.get_pages().keys().copied().collect();
        doc.extract_text(&pages).ok().filter(|t| !t.trim().is_empty())
    })
    .ok()
    .flatten()
}

pub fn extract(full: &Path) -> Result<String> {
    let ext = full.extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default();
    Ok(match ext.as_str() {
        // La bibliothèque PDF peut paniquer sur un fichier abîmé : on le dit, sans s'arrêter.
        "pdf" => printed(full).or_else(|| std::panic::catch_unwind(|| pdf_extract::extract_text(full)).ok().and_then(std::result::Result::ok)).ok_or_else(|| refused("PDF illisible"))?,
        "docx" => docx(full)?.1,
        "pptx" => slides(full)?.iter().enumerate().map(|(i, s)| format!("## Diapositive {}\n{}", i + 1, s["lines"].as_array().into_iter().flatten().filter_map(Value::as_str).collect::<Vec<_>>().join("\n"))).collect::<Vec<_>>().join("\n\n"),
        "xlsx" => read_table(full)?.iter().map(|s| {
            let rows = s["rows"].as_array().into_iter().flatten().map(|r| r.as_array().into_iter().flatten().filter_map(Value::as_str).collect::<Vec<_>>().join(" | ")).collect::<Vec<_>>().join("\n");
            format!("## {}\n{rows}", s["name"].as_str().unwrap_or_default())
        }).collect::<Vec<_>>().join("\n\n"),
        "png" | "jpg" | "jpeg" | "gif" | "webp" => "(image : joins-la au message pour que je la voie)".into(),
        "mp4" | "webm" | "mov" | "m4v" | "mp3" | "wav" | "m4a" | "ogg" | "flac" | "aac" => match crate::studio::probe(full) {
            Some((seconds, sound, size)) => format!("(média : {seconds:.1} s{}{})", if size.is_empty() { String::new() } else { format!(", image {size}") }, if sound { ", avec son" } else { ", sans son" }),
            None => "(média : durée inconnue)".into(),
        },
        _ => {
            let bytes = fs::read(full)?;
            if bytes.iter().take(4000).any(|b| *b == 0) {
                "(fichier binaire, illisible en texte)".into()
            } else {
                String::from_utf8_lossy(&bytes).into_owned()
            }
        }
    })
}
