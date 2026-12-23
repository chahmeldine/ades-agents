# Sources d'inspiration — design-system

Le skill accepte une source LIBRE. La sortie (design-tokens.json) est toujours
identique. Voici comment chaque type est traité.

| Source fournie | Ce que le skill en tire | Fiabilité |
|----------------|-------------------------|-----------|
| Page HTML/CSS | couleurs, rayons, fonts, ombres, espacements, set d'icônes — valeurs réelles du CSS | ★★★★★ |
| URL d'un site | idem, à partir du HTML/CSS rendu | ★★★★☆ |
| Logo / branding | 1–2 couleurs de marque → palette dérivée complète | ★★★☆☆ (forme à compléter) |
| Capture / image | couleurs + formes analysées visuellement | ★★★☆☆ |
| Description texte | "moderne, arrondi, premium" → choix guidés | ★★☆☆☆ |
| Rien (champ libre) | le skill propose un design cohérent, à valider | ★★☆☆☆ |

## Combinaisons recommandées
- **HTML + logo** (cas typique) : le HTML donne la FORME (boutons, cartes,
  rayons, ombres), le logo donne les COULEURS de marque. Le skill fusionne.
- **URL + description** : le site donne la base, la description ajuste le ton.

## Règle de provenance
Chaque décision de design note d'où elle vient (`$meta.source`). Si une valeur
est inventée faute de source, le skill le signale et demande validation.

## Icônes
Le skill DÉTECTE le set utilisé dans la source (classes CSS, balises SVG,
police d'icônes, CDN connu) et le réutilise tel quel pour web ET mobile.
Il n'invente jamais d'icônes. Si aucun set détecté, il en propose un cohérent
avec le style (ex : outline fin → Lucide ; rempli dense → Material Symbols).
