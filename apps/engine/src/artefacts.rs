//! Tout fichier d'un Space est un artefact : un identifiant stable posé sur le fichier et des versions immuables.
//! Portage de `artefacts.py`. Chaque écriture prévient `reactive`, `styx` et `knowledge`.

use std::collections::BTreeSet;
use crate::{db::{int, now, text, uid, Db, Row}, error::{refused, Result}, App};
use regex::Regex;
use rusqlite::params;
use sha2::{Digest, Sha256};
use std::{fs, path::Path, sync::LazyLock};

pub const HUMAN: &str = "Toi";
/// Une personne qui tape enregistre toutes les secondes : ses frappes rapprochées font une seule version.
const MERGE_S: i64 = 120;

static TYPES: LazyLock<Vec<(Regex, &str)>> = LazyLock::new(|| {
    [(r"\.(acrom|canvas\.json)$", "maquette"), (r"\.(md|docx|txt|pdf)$", "document"), (r"\.(csv|xlsx|json)$", "dataset"),
     (r"\.(png|jpe?g|gif|webp|svg)$", "visuel"), (r"\.(ts|tsx|js|jsx|mjs|vue|html|css|py|sh)$", "code")]
        .into_iter().map(|(rx, t)| (Regex::new(&format!("(?i){rx}")).expect("expression fixe"), t)).collect()
});

pub fn type_of(path: &str) -> &'static str {
    TYPES.iter().find(|(rx, _)| rx.is_match(path)).map_or("fichier", |(_, t)| t)
}

pub(crate) fn tracked(path: &str) -> bool {
    path != "SPACE.md" && !path.split('/').any(|part| part.starts_with('.'))
}

pub struct Store<'a> {
    pub db: &'a Db,
    pub data: &'a Path,
    pub project: &'a str,
    pub space: &'a str,
}

impl Store<'_> {
    fn keep(&self, bytes: &[u8]) -> Result<String> {
        let hash: String = Sha256::digest(bytes).iter().map(|b| format!("{b:02x}")).collect();
        let file = self.data.join("versions").join(&hash);
        if !file.exists() {
            fs::create_dir_all(self.data.join("versions"))?;
            fs::write(file, bytes)?;
        }
        Ok(hash)
    }

    pub fn in_space(&self) -> Result<Vec<Row>> {
        self.db.all("select * from artefacts where project=? and space=? and deleted=0 and path not like '.ades/%' order by path", params![self.project, self.space])
    }

    pub fn find(&self, path: &str) -> Result<Option<Row>> {
        self.db.one("select * from artefacts where project=? and space=? and path=? and deleted=0", params![self.project, self.space, path])
    }

    fn register(&self, path: &str) -> Result<Row> {
        let id = format!("art_{}", uid());
        self.db.run("insert into artefacts(id,project,space,path,type,created_at) values(?,?,?,?,?,?)",
            params![id, self.project, self.space, path, type_of(path), now()])?;
        Ok(self.find(path)?.expect("artefact qui vient d'être créé"))
    }

    fn add_version(&self, artefact: &Row, bytes: &[u8], author: &str, mission: Option<&str>) -> Result<()> {
        let id = text(artefact, "id");
        let hash = self.keep(bytes)?;
        let last = self.db.one("select * from artefact_versions where artefact_id=? order by version desc limit 1", [id])?;
        if let Some(last) = &last {
            if text(last, "hash") == hash {
                return Ok(());
            }
            let version = int(last, "version");
            let pinned = Some(version) == artefact.get("stable_version").and_then(|v| v.as_i64())
                || version == 1
                || self.db.one("select 1 from links where target=? and version=?", params![id, version])?.is_some();
            if !pinned && author == HUMAN && text(last, "author") == HUMAN {
                let fresh = chrono::DateTime::parse_from_rfc3339(text(last, "ts"))
                    .is_ok_and(|t| chrono::Utc::now().signed_duration_since(t).num_seconds() < MERGE_S);
                if fresh {
                    return self.db.run("update artefact_versions set hash=?, ts=? where artefact_id=? and version=?", params![hash, now(), id, version]);
                }
            }
        }
        let next = last.as_ref().map_or(0, |l| int(l, "version")) + 1;
        self.db.run("insert into artefact_versions values(?,?,?,?,?,?)", params![id, next, hash, author, mission, now()])?;
        self.db.run("update artefacts set version=?, mission_id=coalesce(?, mission_id) where id=?", params![next, mission, id])
    }

    /// Autour de toute écriture : l'état d'avant est gardé s'il ne l'était pas, puis celui d'après.
    pub fn record_write(&self, path: &str, full: &Path, author: &str, mission: Option<&str>, write: impl FnOnce() -> std::io::Result<()>) -> Result<()> {
        if !tracked(path) {
            return Ok(write()?);
        }
        if full.exists() {
            let before = match self.find(path)? {
                Some(a) => a,
                None => self.register(path)?,
            };
            let who = if int(&before, "version") > 0 { "Hors Acrom" } else { HUMAN };
            self.add_version(&before, &fs::read(full)?, who, None)?;
        }
        write()?;
        let after = match self.find(path)? {
            Some(a) => a,
            None => self.register(path)?,
        };
        self.add_version(&after, &fs::read(full)?, author, mission)?;
        self.db.run("update stale set resolved=? where artefact=? and resolved is null", params![now(), text(&after, "id")])?;
        crate::refs::index(self, path, full)
    }

    /// Un fichier modifié hors d'ADÈS (Word, un autre éditeur) : sa version suit. Vrai si son contenu a changé.
    pub(crate) fn catch_up(&self, a: &Row, known: &str, full: &Path) -> Result<bool> {
        let bytes = fs::read(full)?;
        if self.keep(&bytes)? == known {
            return Ok(false);
        }
        self.add_version(a, &bytes, "Hors Acrom", None)?;
        crate::refs::index(self, text(a, "path"), full)?;
        Ok(true)
    }

    /// Un fichier arrivé sans passer par là (projet généré, ancien dossier) devient un artefact dès qu'on en a besoin.
    pub fn adopt(&self, path: &str, full: &Path) -> Result<Option<Row>> {
        if !tracked(path) || !full.exists() {
            return self.find(path);
        }
        let a = match self.find(path)? {
            Some(a) => a,
            None => self.register(path)?,
        };
        if int(&a, "version") == 0 && full.is_file() {
            self.add_version(&a, &fs::read(full)?, HUMAN, None)?;
        }
        self.find(path)
    }

    fn under(&self, path: &str) -> Result<Vec<Row>> {
        let all = self.db.all("select * from artefacts where project=? and space=? and deleted=0 order by path", params![self.project, self.space])?;
        Ok(all.into_iter().filter(|a| {
            let p = text(a, "path");
            p == path || p.strip_prefix(path).is_some_and(|rest| rest.starts_with('/'))
        }).collect())
    }

    /// Renommer ne change pas l'identifiant : les liens tiennent. Un dossier emporte ses fichiers et leur protection.
    pub fn record_move(&self, src: &str, dst: &str) -> Result<()> {
        for r in self.db.all("select path,fact from protection where project=? and space=? and path<>''", params![self.project, self.space])? {
            let old = text(&r, "path");
            if old == src || old.strip_prefix(src).is_some_and(|rest| rest.starts_with('/')) {
                self.db.run("update or replace protection set path=? where project=? and space=? and path=? and fact=?",
                    params![format!("{dst}{}", &old[src.len()..]), self.project, self.space, old, text(&r, "fact")])?;
            }
        }
        for a in self.under(src)? {
            let to = format!("{dst}{}", &text(&a, "path")[src.len()..]);
            self.db.run("update artefacts set path=?, type=? where id=?", params![to, type_of(&to), text(&a, "id")])?;
        }
        Ok(())
    }

    pub fn record_trash(&self, path: &str) -> Result<()> {
        for a in self.under(path)? {
            self.db.run("update artefacts set deleted=1 where id=?", [text(&a, "id")])?;
        }
        Ok(())
    }
}

fn fact_name_ok(name: &str) -> bool {
    !name.is_empty() && name.chars().count() <= 80 && name.chars().all(|c| c.is_alphanumeric() || "_.-".contains(c))
}

impl App {
    pub fn store<'a>(&'a self, project: &'a str, space: &'a str) -> Store<'a> {
        Store { db: &self.db, data: &self.data, project, space }
    }

    pub fn artefact(&self, id: &str) -> Result<Option<Row>> {
        self.db.one("select * from artefacts where id=? and deleted=0", [id])
    }

    pub fn versions(&self, id: &str) -> Result<Vec<Row>> {
        self.db.all("select version,author,mission_id,ts from artefact_versions where artefact_id=? order by version desc", [id])
    }

    pub fn content_of(&self, id: &str, version: i64) -> Result<Vec<u8>> {
        let row = self.db.one("select hash from artefact_versions where artefact_id=? and version=?", params![id, version])?.ok_or_else(|| refused("Version inconnue"))?;
        Ok(fs::read(self.data.join("versions").join(text(&row, "hash")))?)
    }

    /// Passage en « stable » : par la personne (`by` = None), ou par le THREE qui vient de vérifier.
    /// Renvoie la mission dont tout est validé, s'il y en a une.
    pub fn promote(&self, id: &str, by: Option<&str>) -> Result<Option<String>> {
        let a = self.artefact(id)?.filter(|a| int(a, "version") > 0).ok_or_else(|| refused("Artefact inconnu"))?;
        if by.is_some_and(|b| b != HUMAN) && self.locked(text(&a, "project"), text(&a, "space"), true, text(&a, "path"), "")? {
            return Err(refused("Protégé en écriture : seule la personne le passe en stable"));
        }
        self.db.run("update artefacts set stable_version=version where id=?", [id])?;
        // Valider un document, c'est valider les valeurs qu'on y lit.
        self.db.run("update facts set status='stable', confirmed_by=? where artefact_id=? and author='SIX' and status='en-cours'", params![by.unwrap_or(HUMAN), id])?;
        self.stable_changed(id, int(&a, "version"))?;
        self.announce(&a, by.unwrap_or(HUMAN))?;
        self.knowledge_auto(text(&a, "project"), ""); // le changelog du Space Knowledge suit
        let mission = text(&a, "mission_id").to_string();
        if mission.is_empty() {
            return Ok(None);
        }
        let detail = serde_json::json!({ "artefact": id, "version": int(&a, "version") }).to_string();
        self.db.run("insert into mission_events(mission_id,ts,event,by_agent,reason) values(?,?,?,?,?)", params![mission, now(), "promoted_to_stable", by.unwrap_or(HUMAN), detail])?;
        let open = self.db.one("select 1 from artefacts where mission_id=? and deleted=0 and (stable_version is null or stable_version<>version)", [&mission])?;
        Ok(if open.is_some() { None } else { Some(mission) })
    }

    /// La version validée est annoncée à son Space et à ceux qui la lient et ont encore le droit de la lire.
    fn announce(&self, a: &crate::db::Row, by: &str) -> Result<()> {
        let (project, space, path) = (text(a, "project"), text(a, "space"), text(a, "path"));
        let mut to = BTreeSet::new();
        for link in self.used_by(text(a, "id"))? {
            let other = text(&link, "space").to_string();
            if other != space && !self.hidden(project, &other, space, path, "")? {
                to.insert(other);
            }
        }
        let to = std::iter::once(space.to_string()).chain(to).collect();
        self.publish_event(crate::styx::Event { project, kind: "artefact.stable", space, to, refs: vec![crate::styx::reference(a, 0, "")], sender: by, mission: text(a, "mission_id"),
            data: serde_json::json!({}), key: format!("stable:{}:{}", text(a, "id"), int(a, "version")) })
    }

    pub fn facts(&self, id: &str, retired: bool) -> Result<Vec<Row>> {
        let filter = if retired { "" } else { "and status<>'retired'" };
        self.db.all(&format!("select name,value,author,human,ts,status,confirmed_by,proposal,proposal_by,note from facts where artefact_id=? {filter} order by name"), [id])
    }

    /// Les valeurs successives d'un fact, la plus récente d'abord.
    pub fn fact_past(&self, id: &str, name: &str) -> Result<Vec<Row>> {
        self.db.all("select value,author,ts from fact_history where artefact_id=? and name=? order by id desc limit 30", params![id, name])
    }

    pub fn set_fact(&self, id: &str, name: &str, value: &str, author: &str) -> Result<()> {
        self.put_fact(id, name, value, author)?;
        if crate::records::is_record(id) { self.write_record(id) } else { Ok(()) }
    }

    fn put_fact(&self, id: &str, name: &str, value: &str, author: &str) -> Result<()> {
        let a = self.artefact(id)?.ok_or_else(|| refused("Artefact inconnu"))?;
        if !fact_name_ok(name) {
            return Err(refused("Nom de fact invalide : lettres, chiffres, « _ », « . », « - »"));
        }
        let human = author == HUMAN;
        let old = self.db.one("select value,human,status,proposal from facts where artefact_id=? and name=?", params![id, name])?;
        if let Some(old) = &old {
            if text(old, "value") == value && text(old, "proposal").is_empty() && (text(old, "status") == "stable" || !human) {
                return Ok(());
            }
            if int(old, "human") != 0 && !human {
                return Err(refused(format!("« {name} » a été fixé à la main (« {} »). Ne le change pas : demande d'abord à l'utilisateur.", text(old, "value"))));
            }
            let held = !human && self.locked(text(&a, "project"), text(&a, "space"), true, text(&a, "path"), name)?;
            if !human && (text(old, "status") == "stable" || held) && text(old, "value") != value {
                // Un fact confirmé reste la source de vérité : un agent propose, rien n'est remplacé avant confirmation.
                return self.db.run("update facts set proposal=?, proposal_by=? where artefact_id=? and name=?", params![value, author, id, name]);
            }
        }
        self.db.run("insert into facts(artefact_id,name,value,author,human,ts,status,confirmed_by) values(?,?,?,?,?,?,?,?) on conflict(artefact_id,name) do update set value=excluded.value, author=excluded.author, human=excluded.human, ts=excluded.ts, status=excluded.status, confirmed_by=excluded.confirmed_by, proposal=null, proposal_by=null, note=null",
            params![id, name, value, author, human, now(), if human { "stable" } else { "en-cours" }, human.then_some(author)])?;
        self.db.run("insert into fact_history(artefact_id,name,value,author,ts) values(?,?,?,?,?)", params![id, name, value, author, now()])?;
        if let Some(before) = old.as_ref().map(|o| text(o, "value")).filter(|v| *v != value) {
            self.fact_changed(id, name, before, value)?;
        }
        Ok(())
    }

    fn fact(&self, id: &str, name: &str) -> Result<Row> {
        self.db.one("select * from facts where artefact_id=? and name=?", params![id, name])?.ok_or_else(|| refused(format!("Fact « {name} » inconnu")))
    }

    /// La personne supprime un fact : ce qui s'en servait est à revoir.
    pub fn remove_fact(&self, id: &str, name: &str) -> Result<()> {
        let Some(old) = self.db.one("select value from facts where artefact_id=? and name=?", params![id, name])? else { return Ok(()) };
        self.db.run("delete from facts where artefact_id=? and name=?", params![id, name])?;
        self.fact_changed(id, name, text(&old, "value"), crate::reactive::DELETED)
    }

    /// Confirmer, refuser, retirer ou rétablir un fact. Un agent ne confirme jamais ce qu'il a produit.
    pub fn decide_fact(&self, id: &str, name: &str, action: &str, why: &str, by: &str) -> Result<()> {
        self.settle_fact(id, name, action, why, by)?;
        if crate::records::is_record(id) { self.write_record(id) } else { Ok(()) }
    }

    fn settle_fact(&self, id: &str, name: &str, action: &str, why: &str, by: &str) -> Result<()> {
        let f = self.fact(id, name)?;
        let proposal = text(&f, "proposal");
        let status = text(&f, "status");
        match action {
            "confirm" => {
                let producer = if proposal.is_empty() { text(&f, "author") } else { text(&f, "proposal_by") };
                if status == "retired" {
                    return Err(refused("Ce fact est retiré : rétablis-le d'abord"));
                }
                if status == "stable" && proposal.is_empty() {
                    return Ok(());
                }
                if by == producer {
                    return Err(refused("Tu ne peux pas confirmer ce que tu as produit : un autre agent, ou la personne, doit le faire"));
                }
                let value = if proposal.is_empty() { text(&f, "value") } else { proposal };
                self.db.run("update facts set value=?, status='stable', confirmed_by=?, proposal=null, proposal_by=null, ts=? where artefact_id=? and name=?", params![value, by, now(), id, name])?;
                if !proposal.is_empty() {
                    self.db.run("insert into fact_history(artefact_id,name,value,author,ts) values(?,?,?,?,?)", params![id, name, value, producer, now()])?;
                    if proposal != text(&f, "value") {
                        self.fact_changed(id, name, text(&f, "value"), value)?;
                    }
                }
                if name == "client" && crate::records::is_record(id) { self.link_client(id, Some(value)) } else { Ok(()) }
            }
            "reject" => {
                if !proposal.is_empty() {
                    self.db.run("update facts set proposal=null, proposal_by=null where artefact_id=? and name=?", params![id, name])?;
                    if name == "client" && crate::records::is_record(id) { self.link_client(id, None) } else { Ok(()) }
                } else if status == "en-cours" {
                    self.db.run("delete from facts where artefact_id=? and name=?", params![id, name])
                } else {
                    Err(refused("Ce fact est confirmé : seule la personne peut le retirer"))
                }
            }
            "retire" => {
                self.db.run("update facts set status='retired', proposal=null, proposal_by=null, note=? where artefact_id=? and name=?",
                    params![why.chars().take(300).collect::<String>(), id, name])?;
                self.fact_changed(id, name, text(&f, "value"), "(retiré : obsolète)")
            }
            _ => {
                if status != "retired" {
                    return Err(refused("Ce fact n'est pas retiré"));
                }
                self.db.run("update facts set status='stable', confirmed_by=?, note=null where artefact_id=? and name=?", params![by, id, name])?;
                self.fact_changed(id, name, "(retiré : obsolète)", text(&f, "value"))
            }
        }
    }

    pub fn links_from(&self, project: &str, space: &str) -> Result<Vec<Row>> {
        self.db.all("select * from links where project=? and space=?", params![project, space])
    }

    pub fn used_by(&self, id: &str) -> Result<Vec<Row>> {
        self.db.all("select * from links where target=?", [id])
    }

    /// Un lien est un pointeur vers un identifiant, jamais une copie.
    pub fn link(&self, project: &str, space: &str, target: &str, mode: &str, author: &str) -> Result<String> {
        self.link_fact(project, space, target, mode, None, author)
    }

    pub fn link_fact(&self, project: &str, space: &str, target: &str, mode: &str, fact: Option<&str>, author: &str) -> Result<String> {
        let a = self.artefact(target)?.filter(|a| text(a, "project") == project).ok_or_else(|| refused("Artefact inconnu dans ce projet"))?;
        let pinned = (mode == "figé").then(|| Some(int(&a, "stable_version")).filter(|v| *v > 0).unwrap_or_else(|| int(&a, "version")));
        if let Some(old) = self.db.one("select id from links where project=? and space=? and target=? and coalesce(fact,'')=?", params![project, space, target, fact.unwrap_or_default()])? {
            let id = text(&old, "id").to_string();
            self.db.run("update links set mode=?, version=? where id=?", params![mode, pinned, id])?;
            return Ok(id);
        }
        let id = format!("lien_{}", uid());
        self.db.run("insert into links values(?,?,?,?,?,?,?,?,?)", params![id, project, space, target, fact, mode, pinned, author, now()])?;
        Ok(id)
    }
}
