# contracts

Contrat d'échange front ↔ back (OpenAPI), généré depuis les schémas Zod du
backend : `cd apps/backend && npm run export:openapi`. Le front s'en sert pour
typer ses DTO ; il n'importe jamais les entités ou modèles internes du back.
À régénérer et commiter quand une route ou un schéma change.
