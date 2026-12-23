---
name: branding
description: >
  Génère les assets visuels de base (logo, favicon, header/bannière) à partir
  d'une source libre (texte, image, URL, brief) et les dépose dans
  app-manifest/branding/. Compatible web (SVG/PNG) et mobile (PNG multi-résolution).
  Déclencheurs : "logo", "favicon", "branding", "identité visuelle", "icône app".
---

# Skill : branding

## Rôle
Produire les assets graphiques fondamentaux de l'application et les déposer dans
`app-manifest/branding/`, point de départ pour le code web et mobile.

## Quand l'utiliser
Après `app-spec` (on connaît le nom et le positionnement), en parallèle ou après
`design-system` (les couleurs de marque alimentent les tokens).

## Sorties (toutes dans `app-manifest/branding/`)
| Fichier | Format | Usage |
|---------|--------|-------|
| `logo.svg` | SVG vectoriel | Web, documents, impression |
| `logo-dark.svg` | SVG variante sombre | Mode dark web/mobile |
| `favicon.svg` | SVG 1:1 | Tab navigateur (moderne) |
| `favicon.png` | PNG 32×32 | Fallback navigateurs |
| `icon-512.png` | PNG 512×512 | PWA, stores mobiles |
| `icon-192.png` | PNG 192×192 | PWA Android |
| `og-image.png` | PNG 1200×630 | Open Graph / partage social |
| `SOURCES.md` | Markdown | Traçabilité des décisions |

## Sources acceptées
1. **Brief textuel** — « moderne, tech, bleu marine, lettre initiale stylisée »
2. **Logo existant** — adapter, décliner en variantes et tailles
3. **URL / image de référence** — s'inspirer du style, ne pas copier
4. **Couleurs du design system** — si `design-tokens.json` existe, utiliser
   `color.brand.primary` comme couleur principale du logo

## Procédure

### Étape 1 — Lire le contexte
- Lire `app-manifest/features.md` (nom de l'app, positionnement)
- Si `design-tokens.json` existe : extraire `color.brand.*` et la police titre
- Demander si un logo ou une charte existe déjà

### Étape 2 — Concevoir le concept logo
- Proposer 1 concept principal (icône + logotype ou logotype seul)
- Justifier le style (forme, couleur, typographie) en lien avec le positionnement
- Soumettre à validation AVANT de générer les assets

### Étape 3 — Générer les assets
Pour chaque format listé dans la table des sorties :
- SVG : markup propre, viewBox carré pour icônes, `currentColor` où pertinent
- PNG : export depuis SVG, résolutions exactes
- og-image : composition 1200×630 avec logo centré + fond de marque

### Étape 4 — Mettre à jour le design system
Si `design-tokens.json` existe :
- Vérifier que `color.brand.primary` correspond aux couleurs du logo
- Ajouter ou corriger les tokens si nécessaire

### Étape 5 — Écrire SOURCES.md
Documenter dans `app-manifest/branding/SOURCES.md` :
- Concept retenu et raison
- Couleurs choisies (avec valeurs hex)
- Police utilisée dans le logo (et lien si Google Fonts / libre)
- Lien vers la source d'inspiration si URL

### Étape 6 — Checklist
- [ ] `logo.svg` lisible à 24px et à 200px
- [ ] Variante dark disponible
- [ ] Favicon reconnaissable à 16×16
- [ ] Contraste logo/fond WCAG AA
- [ ] Tous les formats déposés dans `app-manifest/branding/`
- [ ] `SOURCES.md` rempli

## Principes
- Ne jamais copier un logo existant (inspiration ≠ reproduction)
- Le logo doit fonctionner en noir & blanc (test de robustesse)
- Préférer SVG vectoriel pour tout ce qui peut l'être
- Les assets branding alimentent le design system, pas l'inverse
