use std::env;

pub struct AppConfig {
    pub app_name: String,
    pub database_url: String,
    pub database_max_connections: u32,
}

impl AppConfig {
    pub fn from_env() -> Result<Self, env::VarError> {
        Ok(Self {
            app_name: env::var("APP_NAME").unwrap_or_else(|_| String::from("MiniMarket POS")),

            // database_url: env::var("DATABASE_URL")?,
            database_url: env::var("DATABASE_URL").map_err(|error| {
                eprintln!("Variable DATABASE_URL introuvable : {}", error);
                error
            })?,

            database_max_connections: env::var("DATABASE_MAX_CONNECTIONS")
                .unwrap_or_else(|_| String::from("5"))
                .parse()
                .unwrap_or(5),
        })
    }
}
