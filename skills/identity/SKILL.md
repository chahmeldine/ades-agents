---
name: identity
description: >
  Collecte les informations légales et commerciales de l'entreprise/projet
  (raison sociale, SIRET, adresse, contacts) et les consolide dans
  app-manifest/identity.md — fichier LOCAL (jamais poussé sur Git). Ce fichier
  alimente les skills legal (CGV, mentions légales) et les MCP (configuration
  providers). Déclencheurs : "infos entreprise", "identité", "SIRET", "mentions légales",
  "qui sommes-nous", "identity.md".
---

# Skill : identity

## Rôle
Créer et maintenir `app-manifest/identity.md`, la fiche d'identité complète de
l'entreprise/projet. Fichier LOCAL uniquement — ne JAMAIS pousser sur Git.

## Quand l'utiliser
Au démarrage du projet, avant `legal`. Peut être mis à jour si les informations
changent (changement d'adresse, nouveau contact…).

## ⚠️ Sécurité
`app-manifest/identity.md` est dans `.gitignore`. Vérifier que c'est bien le cas
avant de créer le fichier. Ne jamais coller son contenu dans le contexte IA.

## Sorties
1. `app-manifest/identity.md` — fiche d'identité (LOCAL, jamais push)

## Procédure

### Étape 1 — Vérifier le .gitignore
S'assurer que `app-manifest/identity.md` est bien listé dans `.gitignore`.
Si ce n'est pas le cas : l'ajouter AVANT de créer le fichier.

### Étape 2 — Collecter les informations
Poser les questions suivantes (ou lire si déjà fourni) :

**Identité légale**
- Raison sociale (nom légal de l'entreprise)
- Forme juridique (SAS, SARL, auto-entrepreneur, association…)
- SIRET / SIREN
- Numéro de TVA intracommunautaire (si applicable)
- Capital social (si SA/SAS/SARL)
- RCS (tribunal d'inscription)

**Adresse & contacts**
- Adresse du siège social (rue, code postal, ville, pays)
- Email de contact général
- Email DPO / données personnelles
- Téléphone (si public)
- Site web principal

**Représentant légal**
- Nom et prénom du dirigeant
- Qualité (Président, Gérant…)

**Hébergement (pour mentions légales)**
- Nom de l'hébergeur principal (ex : Vercel, OVH, AWS…)
- Adresse de l'hébergeur
- Contact de l'hébergeur

**Application**
- Nom de l'application
- Version courante
- URL de production (web)
- Package name / Bundle ID (mobile)
- Date de lancement prévue

### Étape 3 — Écrire identity.md
Utiliser le template `templates/identity.template.md`.

### Étape 4 — Checklist
- [ ] `app-manifest/identity.md` dans `.gitignore`
- [ ] SIRET vérifié (format : 14 chiffres)
- [ ] Email DPO distinct de l'email général (si traitement de données)
- [ ] Hébergeur renseigné (obligatoire pour mentions légales en France)
- [ ] Aucune donnée sensible dans le contexte IA (mots de passe, clés API)

## Principes
- LOCAL uniquement : ce fichier ne doit jamais quitter la machine du développeur
- Alimentation unidirectionnelle : identity.md → legal, MCP configs (jamais l'inverse)
- À jour : relancer le skill si la situation juridique change
