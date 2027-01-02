create table if not exists missions(id text primary key, project_id text, parent_id text, level text, agent_name text, executor text, verifier text,
  rework_count integer default 0, requester text, task text, status text, created_at text, ended_at text, cost_usd real default 0, tokens integer default 0, summary text, hours real default 0);
create table if not exists mission_events(id integer primary key, mission_id text, ts text, event text, by_agent text, reason text);
create table if not exists chat(id integer primary key, project_id text, ts text, role text, kind text, text text);
create table if not exists models(id text primary key, method text, created_at text);
create table if not exists connections(tool text primary key, method text, url text, secret_key text, created_at text);
create table if not exists custom_models(id text primary key, data text);
create table if not exists levels(level text primary key, choice text);
-- Le modèle choisi à la main pour un seul agent ; space vide = l'agent TWO du projet.
create table if not exists agent_models(project text, space text, level text, choice text, primary key(project, space, level));
-- Les skills d'un agent précis : ajoutés (1) ou retirés (0) sur sa fiche. project vide = la règle pour tous les autres agents.
create table if not exists agent_skills(project text, space text, level text, skill text, given integer, primary key(project, space, level, skill));
create table if not exists mission_usage(id integer primary key, mission_id text, agent text, model text, tokens_in integer default 0, tokens_out integer default 0, tools text, cost_usd real default 0);
create table if not exists audit(id integer primary key, ts text, agent text, keys text, command text, code integer);
create table if not exists artefacts(id text primary key, project text, space text, path text, type text, version integer default 0, stable_version integer, mission_id text, deleted integer default 0, created_at text);
create unique index if not exists artefacts_path on artefacts(project, space, path) where deleted=0;
create table if not exists artefact_versions(artefact_id text, version integer, hash text, author text, mission_id text, ts text, primary key(artefact_id, version));
create table if not exists facts(artefact_id text, name text, value text, author text, human integer default 0, ts text, status text default 'en-cours', confirmed_by text, proposal text, proposal_by text, note text, primary key(artefact_id, name));
create table if not exists fact_history(id integer primary key, artefact_id text, name text, value text, author text, ts text);
create table if not exists links(id text primary key, project text, space text, target text, fact text, mode text, version integer, author text, ts text);
create virtual table if not exists mem using fts5(project unindexed, space unindexed, kind unindexed, path unindexed, body, tokenize='unicode61 remove_diacritics 2');
create table if not exists mem_files(project text, space text, path text, at real, primary key(project, space, path));
create table if not exists inputs(mission text, artefact text, fact text, version integer, value text, ts text, primary key(mission, artefact, fact));
create table if not exists stale(id integer primary key, project text, artefact text, cause text, fact text, old text, new text, via text, direct integer, ts text, resolved text);
create index if not exists stale_open on stale(artefact) where resolved is null;
create table if not exists refs(artefact text, project text, source_space text, source_path text, fact text, primary key(artefact, source_space, source_path, fact));
create table if not exists memory_entries(id text primary key, project text, space text, rule text, cue text, status text, version integer, uses integer, wins integer, losses integer, created_by text, reviewed_by text, approved_by text, source text, evidence text, created_at text, updated_at text);
create table if not exists memory_history(entry text, version integer, rule text, cue text, status text, by_who text, ts text, why text);
create table if not exists memory_uses(mission text, entry text, outcome text, ts text, primary key(mission, entry));
create table if not exists snapshots(id text primary key, project text, space text, kind text, cause text, by_who text, ts text, files integer, skipped integer);
create table if not exists docs_public(project text primary key, token text, ts text, pages text);
create table if not exists docs_sites(project text primary key, url text, ts text, pages integer);
create table if not exists protection(project text, space text, path text default '', fact text default '', r integer, w integer, primary key(project, space, path, fact));
create table if not exists onebot(person text primary key, mode text, since text);
create table if not exists onebot_pending(id text primary key, project text, person text, command text, why text, status text, ts text);
create table if not exists onebot_log(id integer primary key, project text, person text, turn integer, hash text, ts text);
-- Rapport de Review d'une tentative (Minos) : on ajoute, on ne corrige jamais.
create table if not exists reviews(id integer primary key, mission text, attempt integer, verdict text, reason text, files text, ts text, criteria text);
create trigger if not exists reviews_no_update before update on reviews begin select raise(abort, 'un rapport de review ne se modifie pas'); end;
create trigger if not exists reviews_no_delete before delete on reviews begin select raise(abort, 'un rapport de review ne s''efface pas'); end;
-- Styx : événements typés (ajout seul, ordonnés par seq) et ce que chaque consommateur a déjà traité.
create table if not exists styx_events(seq integer primary key autoincrement, id text unique, key text, project text, space text, mission text, type text, sender text, recipients text, refs text, data text, ts text, unique(project, key));
create trigger if not exists styx_no_update before update on styx_events begin select raise(abort, 'un événement ne se modifie pas'); end;
create trigger if not exists styx_no_delete before delete on styx_events begin select raise(abort, 'un événement ne s''efface pas'); end;
create table if not exists styx_deliveries(consumer text, event text, ts text, primary key(consumer, event));
-- Lookout : ce qui est mis en œuvre et surveillé, les relevés, et les triggers (un seul ouvert par cible et par cause).
create table if not exists lookout_targets(id text primary key, project text, kind text, label text, url text, chat text, since text, every integer, unique(project, label));
-- Le journal de Lookout : chaque échange tel qu'il a eu lieu. On ajoute ; on ne réécrit pas ; seule la rétention efface.
create table if not exists lookout_log(seq integer primary key autoincrement, ts text, project text, target text, source text, ok integer, method text, url text, status integer, ms integer, size integer, headers text, body text, note text);
create index if not exists lookout_log_target on lookout_log(target, seq);
create index if not exists lookout_log_project on lookout_log(project, seq);
create trigger if not exists lookout_log_no_update before update on lookout_log begin select raise(abort, 'le journal ne se réécrit pas'); end;
create table if not exists lookout_items(target text, item text, count integer, state text, primary key(target, item));
create table if not exists lookout_triggers(id text primary key, project text, target text, cause text, summary text, ts text, closed_at text);
create unique index if not exists lookout_open on lookout_triggers(target, cause) where closed_at is null;
create table if not exists plans(id text primary key, project text, mission text, status text, ctx text, created_at text);
create table if not exists plan_steps(plan text, id text, space text, task text, needs text, after text, mission text, status text, note text, primary key(plan, id));
-- Moteur Rust : où en est chaque mission de Space, pour reprendre après une coupure ou une réponse de la personne.
create table if not exists engine_missions(id text primary key, next text, state text);
-- Étiquettes posées par la personne sur un fichier, un dossier, un Space ou un projet.
create table if not exists labels(project text, space text, path text, label text, primary key(project, space, path, label));
-- Synchronisation avec un dossier cloud : le lien, et l'état de chaque fichier au dernier passage.
create table if not exists cloud_links(project text, space text, folder text, last_sync text, primary key(project, space));
create table if not exists cloud_seen(project text, space text, path text, hash text, primary key(project, space, path));
-- Ce qui accompagne un identifiant de connexion ; le mot de passe reste dans le coffre.
CREATE TABLE IF NOT EXISTS vault_logins(project TEXT NOT NULL, key TEXT NOT NULL, label TEXT NOT NULL, url TEXT NOT NULL, username TEXT NOT NULL, PRIMARY KEY(project,key));
-- Recherche par le sens : ce qui est déjà indexé, pour ne traiter que les changements.
create table if not exists rag_files(project text, space text, path text, at real, primary key(project, space, path));
-- Connexions à un site sensible (banque, impôts) : demandées par un agent, autorisées par la personne.
create table if not exists login_asks(mission text, host text, ok integer not null default 0, primary key(mission, host));
-- Appareils approuvés pour ADÈS Connect : seule l'empreinte de leur clé est gardée.
create table if not exists devices(id text primary key, name text not null, hash text not null, at text not null);
create table if not exists automations(id text primary key, project text, project_name text, space text, space_name text, space_type text, specs text, trigger text, filter text, minutes integer, instruction text, enabled integer, last_run integer);
create table if not exists automation_seen(rule text, path text, primary key(rule, path));
-- TWO prend le relais : ce qu'il a appris depuis la création (valeur vide : la personne ne sait pas), et son dernier message spontané.
create table if not exists project_info(project text, key text, value text, ts text, unique(project, key));
-- Chaque information de la fiche, à chaque changement : on n'écrase rien. status : « dit », « trouvé », « conseillé » ou « inconnu ».
create table if not exists sheet_log(id integer primary key, project text not null, key text not null, value text not null, status text not null, source text not null, author text not null, ts text not null);
create table if not exists checkins(project text primary key, field text, posted text, paused integer default 0);
-- Informations obligatoires ajoutées en route par THREE (required_info évolutif).
create table if not exists space_needs(project text, space text, item text, by_who text, ts text, primary key(project, space, item));
-- Mise à jour en chaîne : les Spaces de chaque projet, et les changements pour lesquels une tâche est déjà créée.
create table if not exists project_spaces(project text primary key, name text, spaces text);
create table if not exists sheets(artefact text primary key, hash text, path text, mark text, seen text);
-- Ce que chaque document dit d'une chose réelle (client, facture, devis…). « envoi:… » : le message qui l'a emporté.
create table if not exists records(doc text primary key, project text, thing text, client text, at text, seen text, fields text, person text, asked integer default 0);
create index if not exists records_thing on records(thing);
create index if not exists records_client on records(client);
create table if not exists stale_planned(stale integer primary key, artefact text, plan text, ts text);
