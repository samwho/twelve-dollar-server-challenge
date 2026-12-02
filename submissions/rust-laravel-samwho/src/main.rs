mod api;
mod auth;
mod db;

use std::{env, error::Error, path::PathBuf, process::ExitCode, time::Instant};

use laravel::{
    Application,
    config::database::ConnectionConfig,
    db::sqlx::sqlite::{SqliteConnectOptions, SqliteJournalMode, SqliteSynchronous},
    http::middleware::TrimStrings,
};

fn main() -> Result<ExitCode, Box<dyn Error>> {
    let path = PathBuf::from(env::var_os("SQLITE_PATH").ok_or("SQLITE_PATH is required")?);
    let jwt = auth::Jwt::new(&env::var("JWT_SECRET")?)?;
    let sqlite = SqliteConnectOptions::new()
        .filename(path)
        .journal_mode(SqliteJournalMode::Wal)
        .synchronous(SqliteSynchronous::Normal)
        .foreign_keys(true);

    Ok(Application::configure()
        .with_config(move |config, _| {
            let mut connection = ConnectionConfig::sqlite(sqlite);
            // One vCPU; keep a second connection so WAL readers can pass a writer.
            connection.max_connections = 2;
            config.database.default = "sqlite".into();
            config.database.add_connection("sqlite", connection);
            // Direct mode: one idle keep-alive socket per browsing session.
            config.server.max_connections = 32_768;
        })
        .with_middleware(|m, _| {
            // The public IP/hostname is not supplied; this API generates no URLs.
            m.trust_hosts(["*"]);
            // The contract trims whitespace, not NUL characters. The handler trims this field.
            m.replace(TrimStrings::except(["body"]));
        })
        .with_services(move |services| {
            services.instance(jwt);
            services.instance(Instant::now());
        })
        .with_routing(|r, _| {
            r.api_prefix("").api(api::routes);
        })
        .run())
}
