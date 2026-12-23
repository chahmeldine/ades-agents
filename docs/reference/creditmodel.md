# 💳 Modèle de crédits — ADÈS Cloud

Ce document fixe la facturation en crédits et les statuts de modèles. Il complète « Store model logic » (taxonomie domaine × poids, scoring, résolution Agent ↔ Model) et prévaut sur lui pour tout ce qui touche à la facturation, aux statuts de modèles et au domaine `decision`.

---

## 🎯 Périmètre

- Les crédits existent uniquement en version Cloud.
- La facturation est une couche séparée, placée au-dessus de LiteLLM. En auto-hébergé, cette couche n'existe pas : l'utilisateur branche ses propres clés ou ses propres GPU (via dstack).
- Le routage (quel modèle pour quel rôle) ne référence que des identifiants de modèles, jamais des crédits. Une configuration passe donc du Cloud à l'auto-hébergé, et inversement, sans modification.

---

## 🪙 Unité

- **1 crédit = 0,01 € de prix de vente** (100 crédits = 1 €).
- Le décompte interne se fait en millièmes de crédit, pour ne pas arrondir à zéro les appels les plus petits.

---

## 🧮 Formule

```
crédits = coût fournisseur × (1 + marge + coussin de change) ÷ 0,01 €
```

- Le **coût fournisseur** est mesuré après chaque appel, à partir du coût calculé par LiteLLM.
- La **marge** est un paramètre par domaine, dans la configuration de la couche de facturation.
- Le **coussin de change** couvre l'écart entre les fournisseurs qui facturent en dollars et le prix de vente en euros.
- La **table de prix des fournisseurs** est versionnée et recalculée chaque mois.

Illustration (prix fictifs, change ignoré) : un appel de 10 000 tokens en entrée et 1 000 en sortie, avec un modèle à 3 $/M en entrée et 15 $/M en sortie, coûte 0,045 $. Avec une marge de 25 %, la facture est d'environ 5,6 crédits.

---

## 📏 Unité de mesure par domaine

| Domaine | Unité du coût fournisseur |
|---|---|
| `reasoning`, `code`, `generation_text`, `agentic`, `vision` | Tokens (entrée, sortie et cache pondérés) |
| `embedding` | Tokens, par million |
| `generation_image` | Image, selon la résolution |
| `generation_video` | Seconde, selon la résolution |
| `generation_audio` | Minute |
| `decision` | Tokens en entrée (sortie gratuite chez les fournisseurs actuels) |

- **Image et vidéo** : une estimation en crédits s'affiche avant l'appel ; le débit se fait au coût réel après l'appel.

---

## 🏷️ Statuts d'un modèle

Chaque modèle du Model Store porte l'un de ces trois statuts, visible par l'utilisateur.

| Statut | Facturation | Règles |
|---|---|---|
| **Inclus** | Aucune ligne en crédits ; coût absorbé | Quota d'usage équitable par jour et par compte |
| **Crédits** | Selon la formule | Prix en crédits affiché dans le sélecteur |
| **Gratuit fournisseur** | Aucune (le fournisseur tiers ne facture pas) | Exclu automatiquement des Spaces protégés (Finance, Legal) et des projets d'un client entreprise ; chaque modèle a un repli |

- Le palier **Free** n'utilise que des modèles **Inclus**. L'image et la vidéo n'en font pas partie.
- Au lancement, les modèles Inclus passent par des API de fournisseurs. La capacité GPU propre n'est ouverte que lorsque le volume amortit son coût fixe.

---

## 🧭 Domaine `decision`

Nouveau domaine de la taxonomie : modèles non génératifs qui renvoient des choix typés avec probabilités calibrées, sans produire de texte (type Jev). Usages : routage vers le modèle le moins cher compatible, validation des actions des agents, classification.

- Coût **interne, non facturé** à l'utilisateur.
- Les appels sont comptés par projet et par mission, avec un plafond d'appels de décision par mission.
- **Repli** : un petit modèle de texte, local ou peu coûteux, prend le routage si le fournisseur est indisponible ou change de tarif.
- **Auto-hébergé** : les modèles de type Jev ne sont pas auto-hébergeables ; le repli devient le routeur par défaut.

---

## 🔀 Choix du modèle

- Chaque domaine a des **étiquettes remplies automatiquement** à partir des métadonnées des fournisseurs et des classements externes ; la saisie manuelle est réservée aux cas ambigus.
- Chaque rôle d'un Space déclare ce qu'il exige (par exemple pour Coding / FOURTH : domaine `code`, appel d'outils, contexte minimum). Le Model Store renvoie les modèles qui correspondent à ces exigences : la compatibilité est calculée, pas listée à la main.
- Chaque Space et chaque rôle a un **modèle par défaut**. L'utilisateur peut en choisir un autre parmi les modèles compatibles avec le Space ; le coût en crédits de chaque modèle est affiché.
- Un agent ne passe **jamais de lui-même** à un modèle plus cher que son défaut : il prépare, l'utilisateur valide.

---

## 🔁 Repli (modèle indisponible ou crédits insuffisants)

| Catégorie | Comportement |
|---|---|
| Texte et code | Repli automatique vers le modèle compatible le moins cher |
| Image et vidéo | Arrêt, avec une question à l'utilisateur |

---

## 🔑 Clés personnelles

- Les clés API personnelles restent possibles en option, pour les utilisateurs techniques.
- Les crédits gérés existent dès le lancement, parce qu'un Space qui couvre le code, l'image, la vidéo et l'audio demanderait sinon une clé par fournisseur.
