# Tranche démo ADES SYSTEM (Nuxt + Nitro + SQLite)

```
npm install
npm test
npm run dev      # http://127.0.0.1:3000 — lit ../../.env
```

- Réel : `ANTHROPIC_API_KEY` dans `../../.env`. Sans clé (ou `ACROM_HARNESS=fake`) : mode simulé, signalé à l'écran.
- Les agents n'ont ni shell ni accès au Vault. Le Space Coding travaille dans un worktree, branche `acrom/<mission>` ; rien n'est poussé.
- Écarts au plan : coffre local chiffré (Infisical pas encore branché) ; pas de `run_with_secrets` côté agent, le déploiement preview est un bouton humain ; mémoire RAG, `read_stats` et prod non faits.
