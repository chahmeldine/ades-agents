---
name: design-system
description: >
  Construit le design system COMPLET de l'application (couleurs, typographie,
  forme des boutons/cartes, rayons, ombres, espacements, set d'icônes) et le
  matérialise dans design-tokens.json — LA source de vérité unique consommée par
  le web (Nuxt) et le mobile (Flutter). La SOURCE D'INSPIRATION est ouverte :
  page HTML/CSS, URL d'un site, logo/branding, capture, description textuelle, ou
  champ libre (le skill design lui-même). Sortie toujours identique quel que soit
  l'entrée. Penpot (recommandé, gratuit/self-hostable, via son MCP officiel) ou
  Figma (Enterprise uniquement — l'API Variables n'est pas dispo en dessous)
  = sortie optionnelle (push après génération). À utiliser après
  app-spec/branding, avant de coder les pages. Déclencheurs : "design system",
  "tokens", "thème", "style de l'app", "charte", "à partir de cette page/ce site".
---

# Skill : design-system

## Rôle
Produire le langage visuel commun web + mobile à partir d'une source
d'inspiration LIBRE, et le figer dans une source de vérité unique.

## Principe : entrée flexible, sortie fixe
```
SOURCE (au choix, ouvert) ──▶ [analyse] ──▶ design-tokens.json (TOUJOURS le même format)
                                                   │
                                   ┌───────────────┼────────────────┐
                                   ▼               ▼                ▼
                              Nuxt (CSS)     Flutter (Dart)    Penpot/Figma (push, option)
```
Le design system n'est PAS que des couleurs. Il couvre la FORME :
boutons, cartes, typographie, rayons, ombres, espacements, icônes.

## Sources d'inspiration acceptées (ordre de priorité si plusieurs)
1. **Page HTML/CSS fournie** → parser le CSS, extraire les valeurs réelles.
2. **URL d'un site** → récupérer le HTML/CSS rendu, même traitement.
3. **Logo / branding** → extraire les couleurs de marque, déduire la palette.
4. **Capture d'écran / image** → analyser visuellement (couleurs, formes, style).
5. **Description textuelle** → "moderne, épuré, arrondi, premium" → choix guidés.
6. **Champ libre** → si rien n'est fourni, le skill DESIGNE lui-même une
   proposition cohérente, et la soumet à validation.

Règle : combiner les sources si plusieurs (ex : HTML pour la forme + logo pour
les couleurs de marque). Toujours signaler d'où vient chaque décision.

## Ce que le skill extrait / décide (le design system complet)

| Catégorie | Détails à produire |
|-----------|--------------------|
| Couleurs | primary (+ nuances), secondary, neutres, success/warning/danger, surface, texte |
| Typographie | familles (titre/corps), échelle de tailles, graisses, hauteurs de ligne |
| Forme | rayons (boutons, cartes, inputs) : carré / arrondi / pilule |
| Profondeur | ombres (plate vs élevée), bordures |
| Espacements | échelle (compact vs aéré), rythme vertical |
| Icônes | DÉTECTER le set utilisé (Lucide, Material, Heroicons, Phosphor…) et le réutiliser ; sinon en proposer un cohérent avec le style |
| Composants | specs bouton, carte, input, lien (via tokens, pas de valeur brute) |

## Procédure

### Étape 1 — Identifier la source
Déterminer ce que l'utilisateur a fourni (HTML, URL, logo, image, texte, rien).
Si plusieurs : les combiner. Si rien : passer en mode "champ libre" (design
proposé + validation).

### Étape 2 — Analyser / extraire
- HTML/CSS ou URL : lire les déclarations (`background`, `border-radius`,
  `font-family`, `box-shadow`, `padding`…) et relever les valeurs récurrentes.
- Image/capture : analyser visuellement couleurs et formes.
- Logo : extraire 1–2 couleurs de marque, en dériver une palette complète
  (nuances, états, neutres) avec contrastes corrects.
- Détecter le set d'icônes (classes CSS, `<svg>`, nom de police d'icônes,
  références CDN connues). Le déclarer comme choix unique pour web + mobile.

### Étape 3 — Normaliser en tokens (3 niveaux)
1. PRIMITIFS  : valeurs brutes relevées.
2. SÉMANTIQUES : rôles (primary, danger, surface, textPrimary…).
3. COMPOSANTS : tokens d'usage (button.radius, card.shadow…).
Format : W3C DTCG (`templates/design-tokens.template.json`).

### Étape 4 — Écrire la source de vérité
Écrire `app-manifest/design-tokens.json`. Ajouter un champ `iconSet`.
Écrire aussi `app-manifest/components.md` (specs des composants).

### Étape 5 — Générer web + mobile
Lancer Style Dictionary (`templates/style-dictionary.config.js`) :
→ `apps/web/assets/design/` (CSS + tailwind) et `mobile/lib/theme/` (Dart).

### Étape 6 — Push Penpot ou Figma (OPTIONNEL)
Non requis pour que l'app fonctionne.
- **Penpot (recommandé)** : via le MCP officiel `penpot/penpot-mcp` (pas un
  MCP maison — voir `docs/penpot-setup.md`). Nécessite Penpot ouvert dans le
  navigateur avec le plugin MCP connecté ; Claude crée/synchronise les tokens
  directement (`penpot.library.local.createColorToken(...)` etc.).
- **Figma** : le MCP `mcp-servers/figma` écrit les tokens comme Variables
  Figma — **requiert un plan Enterprise Figma**, l'API Variables n'existe pas
  en dessous (Free/Professional/Organization exclus). Voir
  `mcp-servers/figma/README.md`.

### Étape 7 — Valider
- [ ] Contraste texte/fond WCAG AA (≥ 4.5:1).
- [ ] Tous les tokens sémantiques pointent vers un primitif existant.
- [ ] Aucune valeur brute dans un composant (toujours via token).
- [ ] Un seul set d'icônes déclaré, valable web ET mobile.
- [ ] Provenance de chaque décision tracée (quelle source l'a inspirée).

## Principes
- Source d'inspiration LIBRE ; format de sortie FIXE.
- Le design system couvre la forme, pas seulement la couleur.
- Une seule source de vérité (design-tokens.json) → zéro divergence web/mobile.
- Icônes : on RÉUTILISE un set existant, on n'invente pas des icônes.
- Si le skill design en champ libre, il propose et fait valider, jamais en silence.
