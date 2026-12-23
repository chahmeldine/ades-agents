"""Les dix types de Space. Un type définit un environnement de travail ; la protection n'en dépend pas (voir protection.py).

Les anciens noms restent lisibles : Administratif, Legal et Finance sont des Spaces de type Office, Graphic est Design.
"""
import re

TYPES = ("Office", "Knowledge", "Coding", "Design", "Image", "3D", "Movie", "Audio", "Communication", "Custom")

ALIASES = {
    "administratif": "Office", "admin": "Office", "write": "Office", "legal": "Office", "légal": "Office", "finance": "Office",
    "graphic": "Design", "mail": "Communication", "comms": "Communication", "marketing": "Communication",
    "build": "Coding", "data": "Custom",
}

RULES = {
    "Office": "Space de bureautique : les livrables sont des documents (.docx, .xlsx, .csv, .md, .pdf). Jamais de code ni de visuel.",
    "Knowledge": "Space de connaissance : notes en Markdown reliées entre elles par des liens [[titre]], wiki du projet. Une idée par note, un titre clair, des liens vers les notes voisines. C'est le seul Space de savoir du projet : documentation, partie technique, charte de marque, lore, décisions. Un fichier cite les autres Spaces avec {{space:fichier#fact}} au lieu de recopier, pour suivre la source. Ne jamais y écrire de secret.",
    "Coding": "Space de code : les livrables sont des fichiers de code, dans l'arborescence existante.",
    "Image": "Space d'images : dessins, retouches, illustrations (.png, .jpg, .webp, .svg). Tu ne dessines pas pixel par pixel : tu écris des SVG, ou tu décris précisément ce que la personne doit produire ou retoucher.",
    "3D": "Space 3D : modèles, scènes et animations. Les livrables sont des fichiers de scène lisibles (.gltf, .obj, .json) ou des scripts qui les génèrent.",
    "Movie": "Space vidéo : montage et animation. Les livrables sont des plans de montage (liste de plans avec durées, .json ou .md) et des scripts de rendu.",
    "Audio": "Space audio : pistes, voix, musique. Les livrables sont des plans de pistes (.json ou .md), des textes à dire, des scripts de traitement.",
    "Communication": "Space de communication : mails, campagnes, réseaux sociaux. Tu prépares des brouillons ; rien ne part sans la validation de la personne.",
    "Custom": "Space sur mesure : outils métier (CRM, tableaux de bord, générateurs). Les livrables sont des widgets et des données, que la personne peut lire et modifier.",
}

# Anciens types qui, avant la protection par Space, étaient protégés d'office.
LEGACY_PROTECTED = re.compile(r"legal|légal|finance", re.I)


def canon(t: str | None) -> str:
    """Le type canonique, quel que soit l'ancien nom. Un type inconnu devient Custom."""
    raw = (t or "").strip()
    for name in TYPES:
        if raw.lower() == name.lower():
            return name
    return ALIASES.get(raw.lower(), "Custom")


def is_design(t: str | None) -> bool:
    return canon(t) == "Design"


def rules(t: str | None) -> str:
    return RULES.get(canon(t), "")
