<!--
  components.md — Composants de base du design system.
  Spec lisible (PAS de code) : indique quels tokens sémantiques chaque
  composant utilise. Nuxt et Flutter l'implémentent chacun de leur côté,
  mais à partir des mêmes tokens.
-->

# Composants de base — {{NOM_APP}}

> Règle : un composant n'utilise JAMAIS une couleur brute, toujours un token
> sémantique ou un token de composant.

---

## Button (primaire)
- **Fond :** `component.button.primary.bg`
- **Fond survol :** `component.button.primary.bgHover`
- **Texte :** `component.button.primary.text`
- **Rayon :** `component.button.primary.radius`
- **Padding :** X = `paddingX`, Y = `paddingY`
- **États :** normal, survol, désactivé (opacité réduite), chargement (spinner)

## Card
- **Fond :** `component.card.bg`
- **Rayon :** `component.card.radius`
- **Padding :** `component.card.padding`
- **Ombre :** légère (token shadow si défini)

## Input (champ de saisie)
- **Fond :** `component.input.bg`
- **Bordure :** `component.input.border`
- **Rayon :** `component.input.radius`
- **États :** normal, focus (bordure primary), erreur (bordure danger)

## Link
- **Couleur :** `semantic.color.primary`
- **Survol :** souligné
- **Visité :** légèrement atténué (`textMuted`)

<!--
  Ajouter les composants au besoin (badge, modal, tabs...).
  Chaque ajout doit référencer des tokens existants, pas de valeur en dur.
-->
