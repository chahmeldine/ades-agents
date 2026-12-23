# Types de Spaces (v1)

> Note de passation : doc d'avril 2026. Les types de Space et leurs widgets autorisés à jour sont dans `docs/ACROM_UX_Spec.md` (section 5), qui prévaut.

## 🎯 Définition

Un **Space** est un environnement de travail spécialisé.

### Règle fondamentale :
Un Space =  
- un **type d'output**  
- une **interface visuelle adaptée**  
- une **édition manuelle native**  
- une **sidebar chat avec un agent IA dédié**

---

## 🧱 Structure commune à tous les Spaces

### 🧭 Layout global
- Sidebar gauche → navigation projet
- **Zone centrale → dépend du type de Space**
- Sidebar droite → **Chat avec l'agent IA du Space**

### 🤖 Agent IA
Chaque Space possède un **agent chef spécialisé** :
- comprend le contexte du Space
- propose / modifie le contenu
- collabore avec l'utilisateur

---

# 🧩 CORE SPACES

## 1️⃣ Write

**Output :** `.md` `.docx` `.pdf`  

**Interface :** éditeur textuel type Notion / Obsidian  

**Édition manuelle :** oui  

**Fonctionnalités :**
- édition en blocs
- titres, listes, sections
- navigation dans le document
- vue riche / markdown

**Outils open source :**
- TipTap
- Editor.js
- Milkdown

---

## 2️⃣ Graphic

**Output :** `.png` `.jpg` `.svg`  

**Interface :** canvas libre type Figma / Adobe XD  

**Édition manuelle :** oui  

**Fonctionnalités :**
- canvas infini
- drag & drop
- calques
- formes / texte / images
- composition libre

**Outils open source :**
- Penpot
- Excalidraw
- Konva.js
- Fabric.js

---

## 3️⃣ Coding

**Output :** `/src` `/api` `/components`  

**Interface :** éditeur de code type VS Code  

**Édition manuelle :** oui  

**Fonctionnalités :**
- explorateur de fichiers
- édition multi-fichiers
- terminal intégré
- logs
- preview

**Outils open source :**
- Monaco Editor
- Code-Server
- Theia IDE

---

## 4️⃣ Movie

**Output :** `.mp4` `.mov`  

**Interface :** timeline vidéo type CapCut / Premiere  

**Édition manuelle :** oui  

**Fonctionnalités :**
- timeline
- pistes vidéo / audio
- découpe / trim
- transitions
- preview vidéo

**Outils open source :**
- Kdenlive
- Shotcut
- OpenShot
- FFmpeg (backend)

---

## 5️⃣ 3D

**Output :** `.glb` `.obj` `.fbx`  

**Interface :** viewport 3D type Blender / Spline  

**Édition manuelle :** oui  

**Fonctionnalités :**
- navigation caméra
- manipulation objets
- matériaux
- lumières
- scène 3D

**Outils open source :**
- Blender
- Three.js
- Babylon.js

---

# 🧩 EXTENSIONS

## 6️⃣ Audio

**Output :** `.mp3` `.wav`  

**Interface :** waveform audio  

**Édition manuelle :** oui  

**Fonctionnalités :**
- timeline audio
- découpe
- effets
- mix

**Outils open source :**
- Audacity
- WaveSurfer.js

---

## 7️⃣ Data

**Output :** `.csv` `.json` `.xlsx`  

**Interface :** tableur / data viewer  

**Édition manuelle :** oui  

**Fonctionnalités :**
- édition de tables
- tri / filtres
- requêtes
- transformation dataset

**Outils open source :**
- DuckDB
- Datasette
- JSONEditor
- Metabase

---

## 8️⃣ Build

**Output :** `/dist` `.apk` `.ipa` `.exe`  

**Interface :** panel build / logs / artefacts  

**Édition manuelle :** partielle  

**Fonctionnalités :**
- compilation
- logs
- preview build
- export

**Outils open source :**
- Vite
- Tauri
- Docker

---

# ❌ Non recommandé (v1)

## Archive
- pas un environnement créatif
- utilitaire secondaire

---

# 🧠 Vision 

Un Space n'est pas un simple outil.

C'est un **atelier intelligent augmenté par IA** :

- l'utilisateur peut **créer manuellement**
- l'IA peut **assister, générer, corriger**
- les deux coexistent dans le même environnement

---

# 🏗️ Formule finale

Space =
Layout commun
Interface spécialisée
Édition humaine
Agent IA (sidebar)
Output structuré
