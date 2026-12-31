//! PDF et présentations : assembler, extraire et tourner des pages ; écrire un PowerPoint.

use crate::error::{refused, Result};
use lopdf::{Document, Object, ObjectId};
use serde_json::Value;
use std::{collections::BTreeMap, io::Write, path::PathBuf};
use zip::write::SimpleFileOptions;

fn broken(_: impl std::fmt::Display) -> crate::error::Error {
    refused("PDF illisible ou protégé.")
}

/// « 1-3,7 » → [1, 2, 3, 7]. Vide : toutes les pages.
pub(crate) fn pages(wanted: &str, total: u32) -> Result<Vec<u32>> {
    if wanted.trim().is_empty() {
        return Ok((1..=total).collect());
    }
    let mut out = Vec::new();
    for part in wanted.split(',') {
        let (a, b) = part.split_once('-').unwrap_or((part, part));
        let (a, b): (u32, u32) = (a.trim().parse().map_err(|_| refused("Pages attendues : 1-3,7"))?, b.trim().parse().map_err(|_| refused("Pages attendues : 1-3,7"))?);
        if a == 0 || b < a || b > total {
            return Err(refused(format!("Ce PDF a {total} page(s).")));
        }
        out.extend(a..=b);
    }
    Ok(out)
}

/// Assemble les pages choisies de plusieurs PDF, avec une rotation facultative (90, 180, 270).
/// Imprimé par Chrome ou Edge (dont les PDF d'ADÈS).
pub(crate) fn printed_by_chrome(doc: &Document) -> bool {
    let producer = doc.trailer.get(b"Info").ok().and_then(|i| doc.dereference(i).ok()).and_then(|i| i.1.as_dict().ok()?.get(b"Producer").ok()?.as_str().ok().map(<[u8]>::to_vec));
    // La chaîne peut être écrite en UTF-16 : on retire les zéros avant de comparer.
    producer.is_some_and(|p| p.into_iter().filter(|b| *b != 0).collect::<Vec<_>>().windows(4).any(|w| w == b"Skia"))
}

pub(crate) fn assemble(parts: &[(PathBuf, String, i64)]) -> Result<Vec<u8>> {
    let mut output = Document::with_version("1.7");
    let (mut objects, mut kept): (BTreeMap<ObjectId, Object>, Vec<ObjectId>) = Default::default();
    let mut next = 1;
    // La fiche du document est gardée quand tous les PDF viennent de Chrome : leur texte se relit alors sans erreur.
    let (mut chrome, mut info) = (true, None);
    for (path, wanted, turn) in parts.iter().take(50) {
        if turn % 90 != 0 {
            return Err(refused("Rotation de 90, 180 ou 270 degrés."));
        }
        let mut doc = Document::load(path).map_err(broken)?;
        doc.renumber_objects_with(next);
        next = doc.max_id + 1;
        chrome &= printed_by_chrome(&doc);
        info = info.or_else(|| doc.trailer.get(b"Info").and_then(Object::as_reference).ok());
        let all = doc.get_pages();
        for number in pages(wanted, all.len() as u32)? {
            let Some(id) = all.get(&number) else { continue };
            let mut page = doc.get_dictionary(*id).map_err(broken)?.clone();
            // Ce qu'une page hérite de ses parents doit la suivre.
            let mut parent = page.get(b"Parent").and_then(Object::as_reference).ok();
            while let Some(up) = parent {
                let node = doc.get_dictionary(up).map_err(broken)?;
                for key in [b"Resources".as_slice(), b"MediaBox", b"CropBox", b"Rotate"] {
                    if !page.has(key) {
                        if let Ok(value) = node.get(key) {
                            page.set(key, value.clone());
                        }
                    }
                }
                parent = node.get(b"Parent").and_then(Object::as_reference).ok();
            }
            if *turn != 0 {
                let was = page.get(b"Rotate").and_then(Object::as_i64).unwrap_or(0);
                page.set("Rotate", (was + turn).rem_euclid(360));
            }
            // La même page demandée deux fois devient un nouvel objet.
            let target = if kept.contains(id) {
                next += 1;
                (next - 1, 0)
            } else {
                *id
            };
            objects.insert(target, Object::Dictionary(page));
            kept.push(target);
        }
        for (id, object) in doc.objects {
            let skip = matches!(object.type_name(), Ok(b"Page" | b"Pages" | b"Catalog" | b"Outlines" | b"Outline"));
            if !skip {
                objects.entry(id).or_insert(object);
            }
        }
    }
    if kept.is_empty() {
        return Err(refused("Aucune page à garder."));
    }
    if let Some(id) = info.filter(|_| chrome) {
        output.trailer.set("Info", Object::Reference(id));
    }
    let root: ObjectId = (next, 0);
    let catalog: ObjectId = (next + 1, 0);
    for id in &kept {
        if let Some(Object::Dictionary(page)) = objects.get_mut(id) {
            page.set("Parent", root);
        }
    }
    let kids: Vec<Object> = kept.iter().map(|id| Object::Reference(*id)).collect();
    objects.insert(root, Object::Dictionary(lopdf::dictionary! { "Type" => "Pages", "Count" => kids.len() as i64, "Kids" => kids }));
    objects.insert(catalog, Object::Dictionary(lopdf::dictionary! { "Type" => "Catalog", "Pages" => root }));
    output.objects = objects;
    output.trailer.set("Root", catalog);
    output.max_id = next + 1;
    output.renumber_objects();
    output.compress();
    let mut bytes = Vec::new();
    output.save_to(&mut bytes).map_err(broken)?;
    Ok(bytes)
}

fn xml(s: &str) -> String {
    s.chars().filter(|c| !c.is_control()).collect::<String>().replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

const NS: &str = r#"xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships" xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main""#;
const HEAD: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>"#;
const TREE: &str = r#"<p:nvGrpSpPr><p:cNvPr id="1" name=""/><p:cNvGrpSpPr/><p:nvPr/></p:nvGrpSpPr><p:grpSpPr/>"#;
const REL: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships";

fn rels(list: &[(&str, &str, String)]) -> String {
    let body: String = list.iter().map(|(id, kind, target)| format!(r#"<Relationship Id="{id}" Type="{REL}/{kind}" Target="{target}"/>"#)).collect();
    format!(r#"{HEAD}<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">{body}</Relationships>"#)
}

fn shape(id: u32, y: i64, height: i64, size: u32, bold: u8, lines: &[String]) -> String {
    let text: String = lines.iter().map(|l| format!(r#"<a:p><a:r><a:rPr lang="fr-FR" sz="{size}" b="{bold}"/><a:t>{}</a:t></a:r></a:p>"#, xml(l))).collect();
    format!(r#"<p:sp><p:nvSpPr><p:cNvPr id="{id}" name="Texte {id}"/><p:cNvSpPr txBox="1"/><p:nvPr/></p:nvSpPr><p:spPr><a:xfrm><a:off x="685800" y="{y}"/><a:ext cx="10820400" cy="{height}"/></a:xfrm><a:prstGeom prst="rect"><a:avLst/></a:prstGeom></p:spPr><p:txBody><a:bodyPr wrap="square"><a:normAutofit/></a:bodyPr><a:lstStyle/>{}</p:txBody></p:sp>"#, if text.is_empty() { "<a:p/>".into() } else { text })
}

fn theme() -> String {
    let colour = |name: &str, hex: &str| format!(r#"<a:{name}><a:srgbClr val="{hex}"/></a:{name}>"#);
    let colours: String = [("dk1", "000000"), ("lt1", "FFFFFF"), ("dk2", "1C1A2E"), ("lt2", "E8E6F5"), ("accent1", "7B6EF6"), ("accent2", "A79EFA"), ("accent3", "D9D5FF"), ("accent4", "6F6C8C"), ("accent5", "9B98B8"), ("accent6", "4B47A0"), ("hlink", "6A4BE2"), ("folHlink", "4B47A0")].iter().map(|(n, h)| colour(n, h)).collect();
    let font = |name: &str| format!(r#"<a:{name}><a:latin typeface="Calibri"/><a:ea typeface=""/><a:cs typeface=""/></a:{name}>"#);
    let fill = r#"<a:solidFill><a:schemeClr val="phClr"/></a:solidFill>"#;
    let line = format!(r#"<a:ln w="9525">{fill}</a:ln>"#);
    let effect = "<a:effectStyle><a:effectLst/></a:effectStyle>";
    format!(r#"{HEAD}<a:theme xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main" name="ADES"><a:themeElements><a:clrScheme name="ADES">{colours}</a:clrScheme><a:fontScheme name="ADES">{}{}</a:fontScheme><a:fmtScheme name="ADES"><a:fillStyleLst>{fill}{fill}{fill}</a:fillStyleLst><a:lnStyleLst>{line}{line}{line}</a:lnStyleLst><a:effectStyleLst>{effect}{effect}{effect}</a:effectStyleLst><a:bgFillStyleLst>{fill}{fill}{fill}</a:bgFillStyleLst></a:fmtScheme></a:themeElements></a:theme>"#, font("majorFont"), font("minorFont"))
}

/// Une présentation : [{"title": "…", "lines": ["…"]}].
pub(crate) fn presentation(slides: &[Value]) -> Result<Vec<u8>> {
    if slides.is_empty() || slides.len() > 100 {
        return Err(refused("Une présentation a de 1 à 100 diapositives."));
    }
    let mut parts: Vec<(String, String)> = Vec::new();
    let kind = |name: &str, t: &str| format!(r#"<Override PartName="{name}" ContentType="application/vnd.openxmlformats-officedocument.{t}+xml"/>"#);
    let mut types = kind("/ppt/presentation.xml", "presentationml.presentation.main") + &kind("/ppt/slideMasters/slideMaster1.xml", "presentationml.slideMaster") + &kind("/ppt/slideLayouts/slideLayout1.xml", "presentationml.slideLayout") + &kind("/ppt/theme/theme1.xml", "theme");
    let mut links = vec![("rId1", "slideMaster", "slideMasters/slideMaster1.xml".to_string())];
    let ids: Vec<String> = (0..slides.len()).map(|i| format!("rId{}", i + 2)).collect();
    let mut list = String::new();
    for (i, s) in slides.iter().enumerate() {
        let n = i + 1;
        let title = vec![s["title"].as_str().unwrap_or_default().to_string()];
        let lines: Vec<String> = s["lines"].as_array().into_iter().flatten().filter_map(Value::as_str).take(30).map(str::to_string).collect();
        parts.push((format!("ppt/slides/slide{n}.xml"), format!("{HEAD}<p:sld {NS}><p:cSld><p:spTree>{TREE}{}{}</p:spTree></p:cSld></p:sld>", shape(2, 457200, 1143000, 3600, 1, &title), shape(3, 1828800, 4343400, 2000, 0, &lines))));
        parts.push((format!("ppt/slides/_rels/slide{n}.xml.rels"), rels(&[("rId1", "slideLayout", "../slideLayouts/slideLayout1.xml".into())])));
        types.push_str(&kind(&format!("/ppt/slides/slide{n}.xml"), "presentationml.slide"));
        links.push((&ids[i], "slide", format!("slides/slide{n}.xml")));
        list.push_str(&format!(r#"<p:sldId id="{}" r:id="{}"/>"#, 256 + i, ids[i]));
    }
    let map = r#"<p:clrMap bg1="lt1" tx1="dk1" bg2="lt2" tx2="dk2" accent1="accent1" accent2="accent2" accent3="accent3" accent4="accent4" accent5="accent5" accent6="accent6" hlink="hlink" folHlink="folHlink"/>"#;
    parts.push(("[Content_Types].xml".into(), format!(r#"{HEAD}<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"><Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/><Default Extension="xml" ContentType="application/xml"/>{types}</Types>"#)));
    parts.push(("_rels/.rels".into(), rels(&[("rId1", "officeDocument", "ppt/presentation.xml".into())])));
    parts.push(("ppt/presentation.xml".into(), format!(r#"{HEAD}<p:presentation {NS}><p:sldMasterIdLst><p:sldMasterId id="2147483648" r:id="rId1"/></p:sldMasterIdLst><p:sldIdLst>{list}</p:sldIdLst><p:sldSz cx="12192000" cy="6858000"/><p:notesSz cx="6858000" cy="9144000"/></p:presentation>"#)));
    parts.push(("ppt/_rels/presentation.xml.rels".into(), rels(&links)));
    parts.push(("ppt/slideMasters/slideMaster1.xml".into(), format!(r#"{HEAD}<p:sldMaster {NS}><p:cSld><p:spTree>{TREE}</p:spTree></p:cSld>{map}<p:sldLayoutIdLst><p:sldLayoutId id="2147483649" r:id="rId1"/></p:sldLayoutIdLst></p:sldMaster>"#)));
    parts.push(("ppt/slideMasters/_rels/slideMaster1.xml.rels".into(), rels(&[("rId1", "slideLayout", "../slideLayouts/slideLayout1.xml".into()), ("rId2", "theme", "../theme/theme1.xml".into())])));
    parts.push(("ppt/slideLayouts/slideLayout1.xml".into(), format!(r#"{HEAD}<p:sldLayout {NS} type="blank"><p:cSld><p:spTree>{TREE}</p:spTree></p:cSld></p:sldLayout>"#)));
    parts.push(("ppt/slideLayouts/_rels/slideLayout1.xml.rels".into(), rels(&[("rId1", "slideMaster", "../slideMasters/slideMaster1.xml".into())])));
    parts.push(("ppt/theme/theme1.xml".into(), theme()));
    let mut zip = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    let failed = |_| refused("Présentation impossible à écrire.");
    for (name, content) in parts {
        zip.start_file(name, SimpleFileOptions::default()).map_err(failed)?;
        zip.write_all(content.as_bytes())?;
    }
    Ok(zip.finish().map_err(failed)?.into_inner())
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    #[test]
    fn une_presentation_se_relit_et_les_pages_d_un_pdf_se_choisissent() {
        let file = std::env::temp_dir().join(format!("ades-test-{}.pptx", crate::db::uid()));
        std::fs::write(&file, super::presentation(&[json!({ "title": "Bilan <2026>", "lines": ["Ventes", "Suite"] })]).unwrap()).unwrap();
        let text = crate::office::extract(&file).unwrap();
        let _ = std::fs::remove_file(file);
        assert!(text.contains("Bilan <2026>") && text.contains("Suite"));
        assert_eq!(super::pages("1-3,5", 6).unwrap(), [1, 2, 3, 5]);
        assert!(super::pages("7", 6).is_err());
    }
}
