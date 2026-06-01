pub struct Config {
    pub stage: String,
    pub port: u16,
    pub database_url: String,
    pub jwt_secret: String,
    pub jwt_expires_in: i64,
}

impl Config {
    pub fn from_env() -> Self {
        let stage = std::env::var("STAGE").unwrap_or_else(|_| "dev".into());
        let host = std::env::var("DB_HOST").unwrap_or_else(|_| "localhost".into());
        let port_str = std::env::var("DB_PORT").unwrap_or_else(|_| "5432".into());
        let user = std::env::var("DB_USERNAME").expect("DB_USERNAME must be set");
        let password = std::env::var("DB_PASSWORD").expect("DB_PASSWORD must be set");
        let database = std::env::var("DB_DATABASE").expect("DB_DATABASE must be set");
        let port: u16 = std::env::var("PORT")
            .unwrap_or_else(|_| "3000".into())
            .parse()
            .expect("PORT must be a number");
        let jwt_secret = std::env::var("JWT_SECRET").expect("JWT_SECRET must be set");
        let jwt_expires_in: i64 = std::env::var("JWT_EXPIRES_IN")
            .unwrap_or_else(|_| "3600".into())
            .parse()
            .expect("JWT_EXPIRES_IN must be a number");

        let database_url = format!("postgresql://{}:{}@{}:{}/{}", user, password, host, port_str, database);

        Config {
            stage,
            port,
            database_url,
            jwt_secret,
            jwt_expires_in,
        }
    }
}
