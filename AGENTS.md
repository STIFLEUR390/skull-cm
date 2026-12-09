# Skull

Skull est une plateforme SaaS de gestion d'établissements scolaires et de centres de formation au Cameroun : maternelle, primaire, secondaire général et technique, supérieur, CFP. Multi-établissements, bilingue (francophone et anglophone), accessible au téléphone.

## Règles produit à ne jamais casser

- **Multi-établissement réel.** Une seule base, un `school_id` explicite sur chaque table métier. Pas de scope global implicite : le contexte passe par l'utilisateur authentifié et son membership actif, et chaque requête métier filtre l'école explicitement. Toute route qui lit ou écrit des données d'école est couverte par une policy plus un test d'isolation entre deux écoles.
- **Un compte par personne.** Un parent voit tous ses enfants, même répartis dans plusieurs établissements, depuis un seul compte. La relation parent-enfant (`guardianships`) est indépendante de l'école ; l'appartenance à une école (`memberships`) porte le rôle.
- **Historique, jamais d'écrasement.** Une inscription (`enrollments`) est une ligne par élève, par école et par année scolaire. Une promotion crée une nouvelle ligne, elle ne réécrit pas l'ancienne. Idem pour les notes, les paiements et les abonnements.
- **Paiements.** Pas de paiement en ligne obligatoire : le parent ou l'élève paie à la caisse en espèces, ou à la banque selon la procédure que l'établissement décrit lui-même. La saisie crée un paiement en attente ; seul un rôle dédié (intendant, économe, directeur, caissier selon paramétrage) le valide ; le reçu numéroté n'existe qu'après validation. Un reçu émis ne se modifie pas, il s'annule par un mouvement inverse tracé.
- **Monnaie et fuseau.** Montants en francs CFA entiers (`i64`), jamais de flottant, jamais de centimes. Fuseau `Africa/Douala`. Dates au format camerounais.
- **Deux sous-systèmes, un seul code.** Chaque classe, matière et bulletin appartient à un sous-système francophone ou anglophone. Les niveaux, barèmes (note /20 ou lettres GCE A–U / A–F), coefficients et documents diffèrent : ces différences vivent dans les données (seeders et tables de référence), pas dans des `if` éparpillés. L'interface est traduite en FR et EN.
- **Bilingue, français par défaut.** Toute chaîne affichée vient d'une traduction : aucune chaîne en dur dans un handler ou une page. Le français est la langue par défaut, l'anglais la seconde ; l'utilisateur bascule quand il veut et son choix est mémorisé, la langue de l'établissement servant de repli. Les emails transactionnels, les notifications et les PDF sont rendus dans la langue du destinataire. Une page est considérée finie quand elle est utilisable dans les deux langues.
- **Pages publiques.** Le site vitrine (accueil, fonctionnalités, tarifs, FAQ, contact, mentions légales, formulaire d'admission par établissement) est accessible sans session, rendu côté serveur, léger et bilingue. Ces pages ne lisent aucune donnée d'établissement privée et ne dépendent d'aucun module souscrit.
- **Style : shadcn/ui et thèmes.** Composants shadcn/ui copiés dans le dépôt (jamais une dépendance opaque), tokens de thème en variables CSS (primaire, accent, surfaces, succès/alerte/erreur), thème clair et sombre, couleur propre à chaque établissement, contraste AA et cibles tactiles d'au moins 44 px. Aucun style ad hoc hors de ces tokens.
- **Pas de SMS.** Aucune passerelle SMS dans Skull : notifications par email et messagerie interne, temps réel via Reverb. Ne pas ajouter de dépendance SMS.
- **Abonnement SaaS, pas de plugin payant.** Chaque établissement paie un abonnement mensuel ou annuel, puis choisit ses modules facturés à la carte (bibliothèque, SMS, transport, admissions…). Les modules souscrits et les quotas sont des données par établissement, pas des feature flags de déploiement : ne pas confondre `features` (déploiement progressif côté Skull) avec les entitlements d'un établissement.
- **Seeders obligatoires.** Référentiels (régions, cycles, niveaux, séries, matières, coefficients, barèmes, grilles de frais indicatives, rôles, modules) et jeux de démonstration passent par `database/seeders/` avec `upsert` idempotent. Aucune donnée de référence codée en dur dans les handlers.

## Méthode : tests d'abord

1. Écrire le test qui décrit le comportement attendu (HTTP feature test pour les routes, test direct pour le calcul, les jobs et les seeders).
2. Lancer le test, le voir échouer pour la bonne raison.
3. Écrire le minimum de code qui le fait passer, puis refactorer.

Un handler sans test d'accès refusé est incomplet. Un calcul de moyenne, de rang, de reçu ou de montant dû sans test de cas limites est incomplet. Utiliser les seeders et les factories dans les tests plutôt que des insertions manuelles.

## Stack

Application full-stack Laravel for Rust avec frontend Inertia + React + TypeScript + Tailwind.

- Rust edition 2024, crate `laravel-rust` (PostgreSQL, Redis, SQS), lib `app`.
- Frontend : Inertia v3, React 19, TypeScript, Tailwind 4, shadcn/ui, Vite Plus, Node ≥ 22.
- Temps réel : Laravel Reverb (déjà configuré dans `.env`). Fichiers : disque `s3` compatible (RustFS local). Emails uniquement, jamais de SMS.
- Tâches du projet dans Kaneo (projet « Skull Cm ») : chaque fonctionnalité correspond à une tâche et ses sous-tâches.

## Modèle de rôles

Super-admin Skull (exploitant de la plateforme), directeur / proviseur, censeur, surveillant général, intendant / économe, comptable-caissier, chef de département, enseignant, bibliothécaire, parent, élève. Un même utilisateur peut cumuler des rôles dans plusieurs écoles.

## Project Layout

- `src/app.rs` — Application configuration (`Application::configure()`), migrations, auth, routing, and middleware.
- `src/routes/` — Route definitions (`web.rs`, `api.rs`, `channels.rs`).
- `src/http/handlers/` — Request handlers organized by resource.
- `src/http/middleware/` — Application middleware (including `HandleInertiaRequests`).
- `src/models/` — Database models and factories.
- `src/config/` — Application configuration structs.
- `src/console/` — Console commands.
- `src/events/` & `src/listeners/` — Application events and listeners.
- `database/migrations/` — SQL migrations.
- `resources/js/pages/` — Inertia React page components.
- `tests/` — Feature and direct component tests (`#[laravel::test]`).

## Commands

- Run tests: `cargo test` (filter by name, e.g. `cargo test posts`)
- Run app commands: `laravel <command>` (e.g. `laravel route:list`, `laravel list`, `laravel migrate`), or `cargo run -- <command>` if the `laravel` CLI is not installed
- Lint Rust: `cargo clippy --all-targets`
- Format Rust: `cargo fmt`
- Typecheck frontend: `npm run types:check`
- Lint/format frontend: `npm run check` / `npm run check:fix`
- Build frontend assets: `npm run build` (or `npm run build:ssr` for SSR)

## Conventions

- Check the installed framework docs first. Never guess Laravel for Rust APIs from Laravel PHP or other Rust frameworks—use the `writing-laravel-rust-apps` skill to locate and read the exact Markdown docs for the installed `laravel-rust` version.
- Check sibling files before adding new code and match the application's existing patterns. Be disciplined about creating new folders—organize cleanly by domain, keep a model's factory and policy in the same file as the model, and group small sets of events or listeners together rather than splitting every type into its own file.
- Keep handlers lean and resource-oriented, using standard CRUD actions (`index`, `show`, `create`, `store`, `edit`, `update`, `destroy`). When an operation doesn't fit those verbs, create a focused sub-resource handler module rather than adding custom verb functions to an existing resource.
- Write expressive, direct, idiomatic Rust. Favor clear domain names, short cohesive functions, and shallow structure over layers of indirection (no speculative repositories or abstract wrappers). Use comments sparingly—only for a non-obvious *why*, never to narrate what the code does.
- Keep tests straightforward and focused on app behavior. Write HTTP feature tests (`app.get`, `app.post`, etc.) with subsystem fakes (`queue::fake`, `mail::fake`, etc.), and test jobs, listeners, and scheduled logic directly in their own test files. Verify changes with real tests rather than throwaway scripts, and do not test framework behavior itself.

## Skills

Load the relevant skill under `.agents/skills/` when working on these areas:

- `writing-laravel-rust-apps` — Locating version-matched framework docs, application structure, resource handlers, action functions, and Rust style.
- `database-and-models` — Models, typed queries, relationships, forward-only migrations, schema builder, and factories.
- `validation-and-input` — Typed request bodies (`Valid<T>`), query structs (`Query<T>`), authorization hooks, and custom rules.
- `auth-and-authorization` — Session/request authentication, auth pages, `#[policy]` structs, and permission checks.
- `queues-and-workflows` — Queued jobs, durable workflows, events, listeners, and scheduled tasks.
- `testing-laravel-rust-apps` — Writing feature tests, database/factory/seeder setup, faking subsystems, and testing jobs and scheduled code directly.
- `inertia-frontend` — Building Inertia v3 + React + TypeScript pages, forms, shared props, and Vite Plus assets.
- `upgrading-laravel-rust` — Upgrading `laravel-rust` to the latest release and applying applicable changes from the bundled `docs/upgrade.md`.
