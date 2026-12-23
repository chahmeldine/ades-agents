# DNS o2switch en CLI (sous-domaines uniquement)

Pour les domaines dont la zone reste chez o2switch (WordPress/mail en place) :
l'agent ajoute lui-même les enregistrements des nouvelles URLs, sans migrer la zone.

## Mise en place (une fois, par toi)

1. cPanel o2switch → **Sécurité → Gérer les jetons API** → créer un jeton
   (ex. `agent-dns`, sans expiration). Copie-le au moment de la création : il ne
   se réaffiche pas. La fonctionnalité est marquée « expérimentale » par cPanel.
2. Infisical, dossier `/_dns` du projet, trois secrets (saisis dans l'interface,
   jamais dans le chat) :
   - `O2SWITCH_CPANEL_HOST` = `https://plaf.o2switch.net:2083` (sans `/cpsess…`)
   - `O2SWITCH_CPANEL_USER` = ton identifiant cPanel
   - `O2SWITCH_CPANEL_TOKEN` = le jeton
3. `infisical login` si la session a expiré, et `INFISICAL_PROJECT_ID` dans l'environnement.

## Utilisation

```bash
bash scripts/dns.sh list   --domain exemple.com
bash scripts/dns.sh upsert --domain exemple.com --type CNAME --name app --value cname.vercel-dns.com          # simulation
bash scripts/dns.sh upsert --domain exemple.com --type CNAME --name app --value cname.vercel-dns.com --apply  # écrit
bash scripts/dns.sh delete --domain exemple.com --type CNAME --name app --apply
```

Sans `--apply`, rien n'est écrit. Tests : `node --test scripts/dns/dns.test.mjs`.

## Garde-fous (dans le code)

- Jamais la racine du domaine, jamais de wildcard.
- Noms protégés : `www`, `mail`, `smtp`, `imap`, `pop`, `webmail`, `cpanel`, `whm`,
  `ftp`, `autodiscover`, `autoconfig`, `ns1`, `ns2`, `_dmarc`, `*_domainkey*`.
- Types autorisés : `A`, `AAAA`, `CNAME`, `TXT` (jamais `MX`).
- Refus si le nom porte déjà un enregistrement d'un autre type.

## Limites

- Utilise l'API 2 de cPanel (`ZoneEdit`), dépréciée par cPanel mais sans équivalent
  UAPI pour ces fonctions. Écrit d'après la documentation, **à valider en réel**
  (d'abord `list`, puis un `upsert --apply` sur un nom jetable, puis `delete`).
- Un seul provider (o2switch). GoDaddy suivra si besoin, derrière la même commande.
