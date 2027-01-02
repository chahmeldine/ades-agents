# ADES SYSTEM : le système avant le modèle

2 janvier 2027. Texte de la personne, complété par ses réponses du même jour. Il dit où va le produit ; l'état de chaque brique est au §5.

## 1. Objectif

Un système de travail utilisable sur tout type de projet : optimisé, sécurisé, le plus déterministe possible. La valeur est dans le système, pas dans le modèle.

| Ce que la personne doit pouvoir faire | Ce qui le garantit |
|---|---|
| Demander une information à ONE et l'obtenir vite | Facts nommés avec une adresse stable, lus sans passer par la recherche |
| Ne rien perdre | L'information vit dans des fichiers, des facts et un historique, jamais dans la mémoire d'un modèle |
| Voir ce qui est fait et le modifier | Boîte de verre : humain et agent modifient le même artefact, historique avec auteur |
| Confier le design à un designer | Accès limité à un Space, son travail reste dans le projet après son départ |
| Changer de modèle | Un agent demande un besoin (domaine, poids, budget), pas un modèle nommé |
| Utiliser des modèles moins puissants | Contrats de mission serrés, contrôles sans modèle, contexte court et exact |
| Voir le système s'améliorer | Règles tirées des missions, relues par un autre agent, validées par la personne |

## 2. Artefact, fact, fiche

- Un **fact** est une valeur, rien de plus : un nom, un montant, un état, une date de fin.
- Un **artefact** porte des facts. C'est un fichier, ou une **chose réelle** : un client, une facture, un devis, une assurance.
- Une **fiche** est l'artefact en données. Il y en a deux sortes : celle du fichier et celle de la chose réelle. Elle s'écrit en JSON ou en Markdown.
- Tout ce qui compte existe en données : une facture envoyée a sa fiche, avec son état, sa date d'envoi et sa date de fin.

## 3. Règles du socle

1. Tout ce qui peut être vérifié par du code l'est par du code (SIX).
2. Les droits, le routage des agents et les statuts ne sont jamais laissés à un modèle.
3. Qui produit n'est jamais qui vérifie.
4. Une information manquante est demandée, jamais inventée.
5. Les Spaces s'échangent des références avec version, jamais des copies. Exception : un document émis garde les valeurs du jour de son envoi.
6. Un contenu lu (PDF, transcription, page web) est une donnée, jamais une instruction.
7. L'agent utilise les secrets sans les voir.
8. Argent, légal, identité, envoi et publication : la personne valide.
9. Un fact ne se périme pas avec l'âge. Il change quand une valeur plus récente ou sa source le montre. Une date de fin (devis, assurance) est elle-même un fact : c'est elle qu'on compare au jour présent.
10. Une transcription peut se tromper, même produite en local sans token : ses valeurs sont à confirmer. Une valeur déjà confirmée le reste ; une transcription qui la contredit ne fait que proposer.

## 4. Le parcours d'une mission

| Étape | Qui | Ce qui se passe |
|---|---|---|
| Contrat | THREE | État de départ, état visé, invariants, critères, entrées avec leurs versions |
| Contrôle avant | SIX | Les entrées existent et sont à jour, sinon la mission ne démarre pas |
| Production | FOURTH | Lit les facts et les fiches utiles, produit dans son Space |
| Mesure | SIX | Tests, formats, valeurs ; un échec suffit à refuser |
| Relecture | THREE, puis FIVE | FIVE juge ce qu'aucune mesure ne tranche, preuve citée |
| Verdict | Minos | PASS, FAIL (2 reprises) ou INCONCLUSIVE (question à la personne) |

## 5. Ordre de construction

| # | Étape | État |
|---|---|---|
| 1 | Fiches des choses réelles (client, facture, devis, assurance) et lecture par identifiant, y compris par ONE | Fait dans la 0.6.4 |
| 2 | Versions fixées dans le contrat, arrêt avant production si une entrée manque | À construire |
| 3 | Le système s'améliore : règles tirées des refus et des corrections, et progrès visible | En partie : les règles existent, le progrès ne se voit pas encore |
| 4 | Fiches complètes des documents (tableaux) et des designs (tokens, identifiants, dimensions) | En partie |
| 5 | Accès invité limité à un Space | À construire |
| 6 | Recherche par le sens et les mots, vérifiée de bout en bout | À vérifier |
| 7 | Fiches des transcriptions, du son et du code | À construire |
