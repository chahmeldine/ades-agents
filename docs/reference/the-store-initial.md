# 🧠 Agent Store & Skill Store — Architecture

> Note de passation : doc d'avril 2026, le plus ancien sur les Stores. Les versions à jour (Agent Store, Skill Store, Model Store) sont dans `architecture-complete.md` et `tool-store.md`, qui prévalent. Conservé pour l'historique : la stratégie V1 « Agent Store uniquement, skills internes » y est posée.

## 🎯 Objectif
Permettre d'étendre les capacités d'un projet via :
- des **Agents** (cerveaux complets)
- des **Skills** (extensions fonctionnelles)

---

# 🧩 1. Agent Store

## Définition
Marketplace d'agents IA **prêts à l'emploi**.

## Un Agent contient
- rôle (SEO, Dev, QA…)
- logique / prompt
- modèle IA
- permissions
- mémoire
- orchestration
- skills intégrés (de base)

## Exemple
```yaml
id: content-agent
type: writer

skills:
  installed:
    - seo_writing
    - tone_adaptation
```

## Fonction
- Installer un agent dans un projet
- L'utiliser dans : Spaces, Crews, Workflows

---

# 🔧 2. Skill Store

## Définition

Marketplace de capacités unitaires ajoutables aux agents.

## Un Skill contient
- une fonction précise
- inputs / outputs
- règles de compatibilité
- permissions requises

## Exemple
```yaml
id: summarize_pdf

compatible_agent_types:
  - writer

compatible_spaces:
  - write

inputs:
  - pdf

outputs:
  - summary_md
```

## Fonction
- Enrichir un agent existant
- Ajouter des capacités sans recréer un agent

---

# 🔗 3. Relation Agent ↔ Skill

Un agent = assemblage de skills
Un skill = plugin attachable

```yaml
agent: growth-marketer

skills:
  - keyword_research
  - seo_writing
  - analytics_summary
```

---

# 📦 4. Installation (Vault projet)

## Structure
```
/projects/{id}/vault/
  agents/
    content-agent/
      agent.yaml
      skills/
        seo_writing.yaml
        summarize_pdf.yaml
```

## Logique
- Agent → installé dans le projet
- Skill → attaché à un agent

---

# ⚙️ 5. Ajout de Skills

## Flux
1. Ouvrir un agent
2. Voir les skills compatibles
3. Ajouter un skill
4. L'agent est enrichi

---

# 🔒 6. Compatibilité (obligatoire)

```yaml
compatible_agent_types:
  - writer

compatible_spaces:
  - write

required_permissions:
  - file_read
```

✔ évite incohérences
✔ sécurise le système

---

# 🚀 7. Stratégie

## V1
- Agent Store uniquement
- Skills internes (non exposés)
- Ajout de skills contrôlé

## V2
- Skill Store ouvert
- Contributions communauté
- Bundles de skills

---

# 💡 Résumé

Agent = cerveau
Skill = capacité

👉 On installe des Agents
👉 On enrichit avec des Skills

👉 Architecture modulaire, scalable et contrôlée
