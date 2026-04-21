#[derive(Debug, Clone)]
pub struct AppConfig {
    pub server: ServerConfig,
    #[allow(dead_code)]
    pub database: DatabaseConfig,
    pub auth: AuthConfig,
    pub upload: UploadConfig,
}

#[derive(Debug, Clone)]
pub struct ServerConfig {
    #[allow(dead_code)]
    pub host: String,
    pub port: u16,
    pub cors_origins: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct DatabaseConfig {
    #[allow(dead_code)]
    pub url: String,
    #[allow(dead_code)]
    pub db_name: String,
    #[allow(dead_code)]
    pub pool_size: u32,
}

#[derive(Debug, Clone)]
pub struct AuthConfig {
    pub jwt_secret: String,
    pub access_token_ttl_secs: i64,
    pub refresh_token_ttl_secs: i64,
}

#[derive(Debug, Clone)]
pub struct UploadConfig {
    pub dir: String,
    pub max_image_size_mb: u64,
    pub max_attach_size_mb: u64,
}

impl AppConfig {
    pub fn from_env() -> Result<Self, Box<dyn std::error::Error>> {
        Ok(Self {
            server: ServerConfig {
                host: std::env::var("SERVER_HOST").unwrap_or_else(|_| "0.0.0.0".into()),
                port: std::env::var("SERVER_PORT")
                    .ok()
                    .and_then(|p| p.parse().ok())
                    .unwrap_or(9000),
                cors_origins: std::env::var("CORS_ORIGINS")
                    .unwrap_or_else(|_| "http://localhost:3000".into())
                    .split(',')
                    .map(|s| s.trim().to_string())
                    .collect(),
            },
            database: DatabaseConfig {
                url: std::env::var("MONGODB_URL")
                    .unwrap_or_else(|_| "mongodb://127.0.0.1:27017".into()),
                db_name: std::env::var("MONGODB_DB")
                    .unwrap_or_else(|_| "leanote_rs".into()),
                pool_size: std::env::var("DB_POOL_SIZE")
                    .ok()
                    .and_then(|p| p.parse().ok())
                    .unwrap_or(50),
            },
            auth: AuthConfig {
                jwt_secret: std::env::var("JWT_SECRET")
                    .unwrap_or_else(|_| "change-me-in-production".into()),
                access_token_ttl_secs: std::env::var("ACCESS_TOKEN_TTL")
                    .ok()
                    .and_then(|p| p.parse().ok())
                    .unwrap_or(900),
                refresh_token_ttl_secs: std::env::var("REFRESH_TOKEN_TTL")
                    .ok()
                    .and_then(|p| p.parse().ok())
                    .unwrap_or(604800),
            },
            upload: UploadConfig {
                dir: std::env::var("UPLOAD_DIR")
                    .unwrap_or_else(|_| "./uploads".into()),
                max_image_size_mb: std::env::var("MAX_IMAGE_SIZE_MB")
                    .ok()
                    .and_then(|p| p.parse().ok())
                    .unwrap_or(10),
                max_attach_size_mb: std::env::var("MAX_ATTACH_SIZE_MB")
                    .ok()
                    .and_then(|p| p.parse().ok())
                    .unwrap_or(50),
            },
        })
    }
}