<!--
  pages-web.md — Pages WEB, une par une (Nuxt)
  Généré par le skill app-spec. Chaque page est liée à une fonctionnalité.
-->

# Pages Web — {{NOM_APP}}

> Chaque page référence la/les fonctionnalité(s) servie(s) (F1, F2…).
> Aucune page orpheline.

---

## {{/route}}
{{Rôle de la page en une phrase.}}
- **Lié à :** {{F1}}
- **Accès :** {{public | authentifié}}
- **Contenu :** {{éléments principaux de la page}}
- **Actions :** {{ce que l'utilisateur peut y faire}}

## {{/autre-route}}
{{Rôle de la page.}}
- **Lié à :** {{F2}}
- **Accès :** {{public | authentifié}}
- **Contenu :** {{…}}
- **Actions :** {{…}}

<!--
  Pages légales obligatoires (publiques) — à conserver :
-->

## /cgv
Conditions générales de vente.
- **Lié à :** légal
- **Accès :** public
- **Contenu :** texte généré par le skill `legal` (cgv.md)

## /confidentialite
Politique de confidentialité.
- **Lié à :** légal
- **Accès :** public
- **Contenu :** texte généré par le skill `legal` (privacy.md)
