use sqlx::PgPool;
use sqlx::migrate::Migrator;
use std::path::Path;

pub async fn run_migrations(pool: &PgPool) -> Result<(), sqlx::migrate::MigrateError> {
    let migrator = Migrator::new(Path::new("./migrations")).await?;

    migrator.run(pool).await?;

    println!("Migrations PostgreSQL exécutées avec succès !");

    Ok(())
}
