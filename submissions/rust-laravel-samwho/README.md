# Laravel Rust feed API

**Laravel Rust 0.1.4 · Rust 1.99.1 · Laravel's SQLite driver (SQLx 0.9.1, bundled SQLite 3.54.1) · direct HTTP/1.1, no Nginx.**

This is a regular `Application::configure().run()` app. The binary runs Laravel's
`serve` command, with the Foundation kernel, normal runtime, global middleware,
API routing, service container, request IDs, logging and graceful shutdown.
Laravel's default Cargo features (Inertia and MiniJinja) are enabled; the entry
adds `database-sqlite`. There is one build, with no alternate HTTP or database path.

## What the app does differently from the defaults

- **Challenge contract:** Routes have no `/api` prefix. Direct mode doesn't give
  the app its public hostname, so the host middleware accepts any host; this API
  never uses it to generate URLs. Laravel still runs its input middleware. Only
  the post's `body` is exempt from `TrimStrings`: the handler trims whitespace
  without removing NUL characters. Responses use Laravel's typed `Json`,
  including the prescribed error messages.
- **Authentication:** A request-parts extractor resolves the JWT verifier through
  Laravel DI and verifies HS256 and expiry on every write, before Laravel reads
  the JSON body or the handler validates the ID. Only the key and validation
  settings are reused, never a verification result.
- **Database:** Laravel's own connection manager opens the supplied database
  with WAL, `synchronous=NORMAL` and foreign keys. Handlers use `db::query!`
  with bound values and map rows with `db::FromRow`. The feed and post reads
  join the author and count likes in one statement using the existing indexes.
  Creates and likes wait for their statements to finish and commit. No schema
  changes, result caching or custom SQLite workers.
- **Tuning for one CPU:** Two pooled database connections instead of ten, and
  an integer cast on the bound post ID to avoid redundant SQLite query planning.
  The framework listener's connection limit is 32,768 instead of 8,192:
  direct k6 sessions each hold their own keep-alive socket. The app does not
  set an allocator or customize the transport.

## Run

From the challenge root on Ubuntu 24.04 x86_64, run the installer once as root.
Run the seed generator and test runner as a normal user with the challenge's
test prerequisites installed (Node.js 18+, sqlite3, curl, jq, and openssl).

```sh
sudo bash submissions/rust-laravel-samwho/install.sh
bash seed/make-seed.sh
bash test/run.sh submissions/rust-laravel-samwho
```

For a manual run, use `build.sh` and `start.sh`, set `HOST`, `PORT`,
`SQLITE_PATH`, and `JWT_SECRET`, and use a fresh **copy** of the seed.
`start.sh` serves in the foreground at `HOST:PORT` (direct mode: `0.0.0.0:80`).
