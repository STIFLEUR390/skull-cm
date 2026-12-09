# Skull

Plateforme SaaS de gestion des établissements scolaires et des centres de formation du Cameroun.

Skull couvre la maternelle, le primaire, le secondaire général et technique, le supérieur et les centres de formation professionnelle, dans les deux sous-systèmes linguistiques (francophone et anglophone). Un compte parent suit tous ses enfants, même répartis dans plusieurs établissements ; chaque établissement gère ses classes, ses notes, ses bulletins et sa caisse de façon autonome.

> **État : conception.** Le squelette technique (Laravel for Rust + Inertia/React) tourne, mais aucune fonctionnalité métier n'est encore implémentée. Le découpage complet est dans les tâches du projet Kaneo.

## Ce que le logiciel doit faire

- **Multi-établissement** : un seul déploiement, plusieurs écoles et centres de formation, données strictement isolées.
- **Bilingue** : français par défaut, anglais en second ; bascule instantanée mémorisée par utilisateur. Niveaux, matières, barèmes et documents propres au sous-système francophone (notes /20, bulletins trimestriels) ou anglophone (GCE O/L et A/L, lettres A–U / A–F, agrégats). Emails, notifications et PDF dans la langue du destinataire.
- **Site public** : vitrine, fonctionnalités, tarifs, FAQ, contact, mentions légales et formulaire d'admission par établissement, accessibles sans compte, bilingues et légers pour la 3G.
- **Élèves** : dossier complet, matricule, inscription annuelle historisée, transferts entre établissements, admissions en ligne, import de l'existant.
- **Évaluations** : saisie des notes par séquence avec workflow de contrôle, moyennes et rangs par coefficient, bulletins PDF bilingues, décisions de passage.
- **Finances** : grilles de frais et tranches, paiement à la caisse en espèces, paiement bancaire selon la procédure décrite par l'établissement, validation par un rôle dédié, reçu numéroté, impayés et états.
- **Vie scolaire** : personnel, absences et retards, discipline, emploi du temps, documents officiels, annonces.
- **SaaS** : abonnement mensuel ou annuel, puis modules choisis à la carte par le directeur (bibliothèque, transport, admissions…).
- **Portails** : direction, personnel, enseignant, parent, élève — utilisables sur un téléphone d'entrée de gamme, en connexion instable.

Pas de gestion des SMS : les notifications partent par email. Pas de paiement en ligne obligatoire : l'encaissement réel se fait à la caisse ou à la banque.

## Stack

| Couche | Choix |
|---|---|
| Framework | [Laravel for Rust](https://laravel.com/rust) 0.3 (crate `laravel-rust`) |
| Langage | Rust (edition 2024) |
| Base | PostgreSQL |
| Frontend | Inertia v3 + React 19 + TypeScript + Tailwind 4, composants shadcn/ui, build Vite Plus |
| Asynchrone | Redis (cache, queues), workers intégrés |
| Temps réel | Laravel Reverb (websockets) |
| Fichiers | S3 compatible (RustFS), disque `s3` par défaut |
| Notifications | email et messagerie interne uniquement (pas de SMS) |
| Node | ≥ 22.18 |

## Démarrage

Prérequis : Rust stable, Node ≥ 22.18, PostgreSQL, Redis, et un serveur Reverb accessible.

```bash
cp .env.example .env      # puis renseigner DATABASE_URL, APP_KEY, Redis, Reverb, S3
cargo run -- migrate      # applique les migrations
cargo run -- db:seed      # référentiels et données de démonstration
npm install
npm run dev               # serveur Rust + worker de queue + Vite
```

Commandes utiles :

```bash
cargo test                     # suite de tests (tests d'abord)
cargo clippy --all-targets     # lint Rust
cargo fmt                      # format
npm run types:check            # typecheck TypeScript
npm run check                  # lint / format frontend
npm run build                  # assets de production
cargo run -- route:list        # routes enregistrées
```

## Variables d'environnement essentielles

| Variable | Rôle |
|---|---|
| `DATABASE_URL` | connexion PostgreSQL |
| `REDIS_URL` | cache et file d'attente des jobs |
| `MAIL_*` | envoi des emails (notifications, invitations, reçus) |
| `REVERB_*` / `VITE_REVERB_*` | serveur et client websockets |
| `AWS_*` | stockage S3 compatible (pièces jointes, photos, PDF) |

## Structure du dépôt

```
src/
  app.rs                  configuration de l'application (migrations, auth, middleware)
  routes/                 web.rs, api.rs, channels.rs (websockets)
  http/handlers/          handlers par ressource
  models/                 modèles, factories et policies
  config/                 configuration applicative
database/
  migrations/             migrations Rust (forward-only)
  seeders/                référentiels camerounais et jeux de démonstration
resources/js/pages/       pages Inertia React
tests/                    tests HTTP et tests unitaires (#[laravel::test])
.agents/skills/           guides du framework pour les agents de codage
```

## Règles d'architecture

- `users` est global ; `memberships(user, school, role)` porte l'appartenance à une école ; `guardianships(parent, student)` relie un parent à ses enfants sans dépendre de l'école.
- Chaque table métier porte un `school_id` explicite et chaque requête filtre l'école : pas de scope global implicite, mais une policy et un test d'isolation par route.
- Une inscription est une ligne par élève, école et année : une promotion crée une ligne, elle n'écrase jamais l'historique.
- Montants en francs CFA entiers (`i64`), fuseau `Africa/Douala`.
- Toute différence entre sous-systèmes francophone et anglophone vit dans les données, pas dans des conditions éparpillées dans le code.
- Aucune chaîne affichée en dur : tout passe par les traductions, le français étant la langue par défaut.
- Le style vient uniquement des composants shadcn/ui et des tokens de thème (clair/sombre, couleur par établissement).
- Développement piloté par les tests : le test d'abord, puis la fonctionnalité.

## Suivi du travail

Le découpage (11 chantiers, une soixantaine de tâches) est tenu dans Kaneo, projet **Skull Cm**. Chaque tâche décrit les tests attendus et sa Definition of Done.

## Licence

MIT — voir [LICENSE](LICENSE).
