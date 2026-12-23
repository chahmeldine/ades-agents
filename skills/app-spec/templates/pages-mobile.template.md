<!--
  pages-mobile.md — Écrans MOBILE, un par un (Flutter)
  Généré par le skill app-spec. Chaque écran est lié à une fonctionnalité.
  La navigation mobile diffère du web (onglets, pile d'écrans).
-->

# Écrans Mobile — {{NOM_APP}}

> Chaque écran référence la/les fonctionnalité(s) servie(s) (F1, F2…).
> Penser navigation : onglets (bottom bar), pile (push/pop).

---

## Navigation principale
{{ex : bottom bar à 3 onglets — Accueil · Recherche · Profil}}

---

## {{NomScreen}}
{{Rôle de l'écran en une phrase.}}
- **Lié à :** {{F1}}
- **Accès :** {{public | authentifié}}
- **Navigation :** {{onglet | poussé depuis X}}
- **Contenu :** {{éléments principaux}}
- **Actions :** {{ce que l'utilisateur peut y faire}}

## {{AutreScreen}}
{{Rôle de l'écran.}}
- **Lié à :** {{F2}}
- **Accès :** {{public | authentifié}}
- **Navigation :** {{…}}
- **Contenu :** {{…}}
- **Actions :** {{…}}

<!--
  Les CGV / confidentialité sur mobile sont généralement accessibles
  depuis un écran "Paramètres" ou "À propos", pas en onglet principal.
-->

## SettingsScreen
Paramètres et liens légaux.
- **Lié à :** légal
- **Accès :** authentifié
- **Contenu :** lien CGV, lien confidentialité, déconnexion
