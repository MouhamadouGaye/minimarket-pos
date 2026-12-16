// - PgPoolOptions : configure notre pool de connexions.
// - PgPool : représente le pool que nous utiliserons dans l'application.
// - async fn : indique que cette fonction réalise une opération asynchrone.
// - &AppConfig : reçoit une référence à notre configuration, sans en prendre possession.
// - Result<PgPool, sqlx::Error> : renvoie le pool si tout fonctionne, ou une erreur SQLx.
// - .connect(...) : établit la connexion à PostgreSQL.
// - .await : attend le résultat de cette opération asynchrone.

use sqlx::PgPool;

use sqlx::postgres::PgPoolOptions;

use crate::config::AppConfig;

pub async fn create_pool(config: &AppConfig) -> Result<PgPool, sqlx::Error> {
    PgPoolOptions::new()
        .max_connections(config.database_max_connections)
        .connect(&config.database_url)
        .await
}
