# SoundBuilder - Rust MVP

An application for creating short compositions (30-60 seconds), sharing them, remixing (forking) them, and trading presets on a marketplace.

## Features

- 🎵 Create short music compositions
- 🔄 Fork/remix projects, including their tracks and clips
- ❤️ Likes and comments
- 🛒 Preset marketplace
- 🎧 Audio rendering to WAV with a built-in synthesizer
- 🔐 JWT-based authentication
- 💳 Stripe payments (payment intents + webhook)
- 📦 S3-compatible file storage (MinIO)
- 📚 OpenAPI documentation

## Architecture

The project is organized as a modular Cargo workspace:

- `crates/api` - Axum web server, routes and handlers
- `crates/domain` - Business logic, entities and the Builder pattern
- `crates/infra` - Repository pattern, SQLx queries, S3, Stripe, email
- `crates/render` - Audio rendering service and synthesizer
- `crates/common` - Shared types, config, error handling
- `seed` - Loads development data

## Technologies

- **Backend**: Rust (stable), Axum, Tokio
- **Database**: PostgreSQL, SQLx
- **Storage**: MinIO (S3-compatible)
- **Authentication**: JWT, Argon2
- **Payment**: Stripe (REST API)
- **Documentation**: OpenAPI (utoipa)
- **Observability**: tracing, tower-http

## Quick Start 🚀

### Start with a Single Command

To start the application with a single command:

```bash
# Detailed startup script (recommended)
./start.sh

# Or the quick one
./quick-start.sh
```

These scripts:
- ✅ Check the required tools
- ✅ Create the environment file
- ✅ Start all services
- ✅ Wait for the services to be ready
- ✅ Print usage information

The services use ports 3000 (API), 5432 (PostgreSQL), 9000 and 9001 (MinIO). Startup fails if another program already listens on one of them.

## Manual Setup

### Requirements

- Rust 1.89+
- Docker & Docker Compose
- PostgreSQL (comes with Docker)
- MinIO (comes with Docker)

### 1. Clone the repository

```bash
git clone <repository-url>
cd tune-forge
```

### 2. Create the environment file

```bash
cp env.example .env
```

Edit `.env` to set the configuration you need.

### 3. Start the services with Docker Compose

```bash
docker-compose up -d db minio
```

### 4. Load the seed data

```bash
cargo run --bin seed
```

This creates the user `testuser` (password `password123`) with a sample project and four presets. It is safe to run more than once.

### 5. Start the API server

```bash
cargo run --bin api
```

The API server runs at `http://localhost:3000`.

Database migrations are embedded in the binaries and run automatically when the API or the seed starts, so there is no separate migration step.

## Development with Docker

### Start all services

```bash
docker-compose up
```

### Start only the API for development (with hot reload)

```bash
docker-compose up api-dev
```

`api-dev` uses the same port as `api`, so stop `api` first.

## API Documentation

The API documentation is available through Swagger UI at `http://localhost:3000/docs`.

Successful responses are wrapped as `{ "data": ..., "message": null }` and errors are returned as `{ "error": "..." }`. List endpoints accept `page` and `per_page` (default 20, maximum 100) and return `{ data, page, per_page, total, total_pages }`.

## Running Tests

```bash
# Run all tests
cargo test

# Domain tests only
cargo test -p domain

# API tests only
cargo test -p api
```

The API tests run against a real PostgreSQL server: each test creates its own temporary database, so `DATABASE_URL` (from the environment or `.env`) must point at a reachable server, for example the one from `docker-compose up -d db`. They need neither MinIO nor Stripe.

## API Endpoints

🔒 marks endpoints that require an `Authorization: Bearer <token>` header.

### Authentication
- `POST /auth/signup` - Register a user
- `POST /auth/login` - Log in
- `GET /me` 🔒 - Current user info

### Projects
- `POST /projects` 🔒 - Create a project
- `GET /projects/:id` - Project details with tracks and clips
- `GET /feed` - Feed of public projects
- `POST /projects/:id/tracks` 🔒 - Add a track (owner only)
- `POST /tracks/:id/clips` 🔒 - Add a clip (owner only)
- `POST /projects/:id/fork` 🔒 - Fork a project with its tracks and clips
- `POST /projects/:id/like` 🔒 - Like a project
- `DELETE /projects/:id/like` 🔒 - Remove a like
- `POST /projects/:id/comments` 🔒 - Add a comment
- `GET /projects/:id/comments` - List comments

Private projects are visible only to their owner; everyone else gets a 404.

### Rendering
- `POST /projects/:id/render` 🔒 - Start a render job
- `GET /render-jobs/:job_id` - Render job status
- `GET /render-jobs/:job_id/audio` - Download the rendered WAV

### Presets
- `GET /presets` - Listed presets
- `GET /presets/:id` - Preset details
- `POST /presets` 🔒 - Create a preset

The contents (`data_json`) of a paid preset are returned only to its owner and to users who bought it.

### Payment
- `POST /checkout/preset/:id` 🔒 - Create a Stripe payment intent
- `POST /webhooks/stripe` - Stripe webhook; records the purchase

### Health
- `GET /health` - Checks the API and its database connection

## Payments

Set `STRIPE_SECRET_KEY` and `STRIPE_WEBHOOK_SECRET` in `.env`. Without them the API still runs, but checkout answers 502 and webhooks are rejected.

1. The client calls `POST /checkout/preset/:id` and receives a `client_secret`. The price is always read from the database.
2. The client confirms the payment with Stripe.js.
3. Stripe sends `payment_intent.succeeded` to `POST /webhooks/stripe`. The signature is verified and the purchase is recorded; a purchase is never recorded before this event arrives.

To receive webhooks locally:

```bash
stripe listen --forward-to localhost:3000/webhooks/stripe
```

## Database Schema

### Main Tables
- `users` - User information
- `follows` - Who follows whom (no endpoints yet)
- `projects` - Music projects
- `tracks` - Tracks within a project
- `clips` - Clips within a track
- `presets` - Preset marketplace
- `likes` - Project likes
- `comments` - Project comments
- `assets` - Rendered files
- `purchases` - Preset purchases
- `render_jobs` - Render job status

## Builder Pattern

Entities are created in the domain layer using the Builder pattern:

```rust
// Creating a clip
let clip = ClipBuilder::new()
    .start_bar(0)
    .length_bars(4)
    .pattern_json(pattern_data)
    .build()?;

// Creating a track
let track = TrackBuilder::new(TrackType::Drums)
    .volume(0.8)
    .pan(-0.5)
    .order_index(1)
    .add_clip(clip)
    .build()?;

// Creating a project
let project = SoundProjectBuilder::new("My Song".to_string())
    .bpm(120)
    .key("C".to_string())
    .time_signature("4/4".to_string())
    .is_public(true)
    .add_track(track)
    .build()?;
```

## Development Notes

### Render Service
Render jobs run in the background. The job status is stored in the `render_jobs` table and the audio in object storage, so both survive a restart; jobs that were still running when the server stopped are marked as failed on the next start.

The synthesizer (`crates/render/src/synth.rs`) produces 16-bit stereo WAV at 44.1 kHz, capped at 60 seconds. Every step of a pattern is a sixteenth note and the pattern loops for the length of its clip:

```json
{
  "steps": [1, 0, 0, 0, 1, 0, 0, 0],
  "velocity": 0.8,
  "sound": "kick",
  "note": "C2",
  "notes": ["C2", "F2"],
  "chord": "Am"
}
```

- `sound` (Drums): `kick`, `snare` or `hihat`
- `note` / `notes` (Bass, Lead): note names such as `C2` or `F#4`; `notes` cycles on every hit
- `chord` (Chords): chord names such as `Cmaj`, `Am` or `G7`

Missing pitches fall back to the project's key. The sounds are simple synthesized waveforms; `fundsp` or `kira` could be used for a richer engine.

### Email
`EmailService` only logs the messages it would send; it is not connected to an email provider.

### Test Coverage
- Domain builder pattern tests
- Validation tests
- Synthesizer and webhook signature tests
- End-to-end API tests against a real database (auth, privacy, likes, comments, forks, rendering, purchases)

### Production Readiness
- Replace the environment variables with production values
- Replace the JWT secret with a strong value
- Tune the database connection pool settings
- Add rate limiting
- Connect the email service to a provider
- Expand monitoring and logging

## License

MIT License
