---
name: legal
description: >
  Génère les documents légaux de l'application (CGV, politique de confidentialité,
  mentions légales) à partir de app-manifest/identity.md et des fonctionnalités.
  Produit app-manifest/legal/cgv.md, privacy.md et mentions-legales.md. Conforme
  RGPD et droit français. Déclencheurs : "CGV", "confidentialité", "mentions légales",
  "RGPD", "politique de confidentialité", "legal".
---

# Skill : legal

## Rôle
Générer les documents légaux obligatoires pour une application web/mobile vendue
ou distribuée en France/UE, à partir des informations de `app-manifest/identity.md`
et des fonctionnalités de `app-manifest/features.md`.

## ⚠️ Avertissement
Les documents produits par ce skill sont un point de départ. Ils ne remplacent
pas un avis juridique professionnel pour des activités sensibles (données de santé,
services financiers, enfants mineurs…). Faire relire par un avocat pour ces cas.

## Quand l'utiliser
Après `identity` (les infos entreprise sont disponibles) et après `app-spec`
(on connaît les fonctionnalités et les traitements de données).

## Sorties (dans `app-manifest/legal/`)
| Fichier | Contenu | Push Git |
|---------|---------|----------|
| `mentions-legales.md` | Éditeur, hébergeur, propriété intellectuelle | ✅ |
| `privacy.md` | Politique de confidentialité RGPD | ✅ |
| `cgv.md` | CGV (si vente en ligne) | ✅ |

## Procédure

### Étape 1 — Lire les sources
- `app-manifest/identity.md` : données légales de l'entreprise
- `app-manifest/features.md` : fonctionnalités → types de données traitées
- `app-manifest/pages-web.md` / `pages-mobile.md` : pages de collecte (formulaires, auth…)

### Étape 2 — Inventaire des traitements de données (RGPD)
Pour chaque donnée collectée, identifier :
- Nature (nom, email, géolocalisation, paiement…)
- Base légale (consentement, contrat, intérêt légitime, obligation légale)
- Durée de conservation
- Sous-traitants (Supabase, Stripe, Vercel, Google Analytics…)
- Transferts hors UE (Vercel/AWS en UE ?)

### Étape 3 — Générer mentions-legales.md
Sections obligatoires (art. 6 LCEN) :
- Éditeur (raison sociale, adresse, email, SIRET, capital)
- Directeur de publication
- Hébergeur (nom, adresse, contact)
- Propriété intellectuelle
- Limitation de responsabilité

### Étape 4 — Générer privacy.md
Sections RGPD obligatoires (art. 13/14 RGPD) :
- Responsable du traitement
- DPO (si applicable)
- Données collectées et finalités
- Base légale de chaque traitement
- Durées de conservation
- Destinataires et sous-traitants
- Transferts hors UE et garanties
- Droits des personnes (accès, rectification, effacement, portabilité, opposition)
- Gestion des cookies (si web)
- Modifications de la politique
- Contact pour exercer les droits

### Étape 5 — Générer cgv.md (si vente en ligne)
Sections obligatoires (art. L111-1 à L112-1 Code de la consommation) :
- Objet et champ d'application
- Produits/services proposés
- Prix (TTC, TVA)
- Modalités de paiement
- Délais de livraison/accès
- Droit de rétractation (14 jours pour B2C)
- Garanties légales
- Responsabilité
- Litiges et médiation
- Droit applicable (droit français)

### Étape 6 — Checklist
- [ ] Tous les champs `{{PLACEHOLDER}}` remplacés par les vraies valeurs
- [ ] Date de dernière mise à jour présente dans chaque document
- [ ] Sous-traitants listés avec leurs politiques de confidentialité linkées
- [ ] Transferts hors UE documentés (standard contractual clauses si nécessaire)
- [ ] Email de contact DPO distinct et fonctionnel
- [ ] Droit de rétractation présent si e-commerce B2C

## Principes
- Basé sur le droit français (LCEN, RGPD, Code de la consommation)
- Documents Markdown → transformables en HTML, PDF ou page web
- Pas de jargon inutile : lisible par un utilisateur ordinaire
- Mise à jour obligatoire si les traitements ou sous-traitants changent
