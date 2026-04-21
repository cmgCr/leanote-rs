use leanote_core::dto::auth::{LoginReq, LoginRes, RegisterReq};
use leanote_core::model::user::{User, UserRole, UserStatus};
use leanote_core::AppError;
use leanote_db::repo::UserRepo;

use chrono::Utc;
use jsonwebtoken::{encode, decode, DecodingKey, EncodingKey, Header, Validation};
use serde::{Deserialize, Serialize};
use argon2::{Argon2, PasswordHash, PasswordHasher, PasswordVerifier};
use password_hash::SaltString;
use rand_core::OsRng;
use md5::Md5;
use digest::Digest;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Claims {
    pub sub: String,
    pub role: String,
    pub exp: i64,
    pub iat: i64,
}

pub struct AuthService<R: UserRepo> {
    user_repo: R,
    jwt_secret: String,
    access_token_ttl: i64,
    refresh_token_ttl: i64,
}

impl<R: UserRepo> AuthService<R> {
    pub fn access_token_ttl(&self) -> i64 {
        self.access_token_ttl
    }

    pub fn jwt_secret(&self) -> &str {
        &self.jwt_secret
    }
}

impl<R: UserRepo> AuthService<R> {
    pub fn new(
        user_repo: R,
        jwt_secret: String,
        access_token_ttl: i64,
        refresh_token_ttl: i64,
    ) -> Self {
        Self {
            user_repo,
            jwt_secret,
            access_token_ttl,
            refresh_token_ttl,
        }
    }

    pub async fn register(&self, req: RegisterReq) -> Result<User, AppError> {
        if self.user_repo.find_by_email(&req.email).await?.is_some() {
            return Err(AppError::Conflict("Email already exists".into()));
        }
        if self
            .user_repo
            .find_by_username(&req.username)
            .await?
            .is_some()
        {
            return Err(AppError::Conflict("Username already exists".into()));
        }

        let password_hash = Self::hash_password(&req.password)?;

        let now = Utc::now();
        let user = User {
            id: None,
            username: req.username,
            email: req.email,
            password: Some(password_hash),
            password_salt: None,
            logo: String::new(),
            last_usn: 0,
            role: UserRole::Normal,
            status: UserStatus::Active,
            created_at: now,
            updated_at: now,
        };

        self.user_repo.insert(user).await
    }

    pub async fn login(&self, req: LoginReq) -> Result<LoginRes, AppError> {
        let mut user = self
            .user_repo
            .find_by_email(&req.email)
            .await?
            .ok_or(AppError::Unauthorized("Invalid credentials".into()))?;

        let stored_password = user.password.as_deref().unwrap_or("");

        let verified = Self::verify_password(&req.password, stored_password)?;

        if !verified {
            return Err(AppError::Unauthorized("Invalid credentials".into()));
        }

        // If the password was a legacy hash, upgrade it to argon2
        if Self::is_legacy_hash(stored_password) {
            if let Some(new_hash) = Self::upgrade_legacy_password(&req.password)? {
                user.password = Some(new_hash);
                user.updated_at = Utc::now();
                let _ = self.user_repo.update(user).await;
            }
        }

        let user = self
            .user_repo
            .find_by_email(&req.email)
            .await?
            .ok_or(AppError::Internal("User disappeared after update".into()))?;

        let id = user.id.ok_or(AppError::Internal("User has no id".into()))?;
        let role = match user.role {
            UserRole::Admin => "admin",
            UserRole::Normal => "normal",
        };

        let now = Utc::now().timestamp();
        let claims = Claims {
            sub: id.to_hex(),
            role: role.to_string(),
            exp: now + self.access_token_ttl,
            iat: now,
        };

        let access_token = encode(
            &Header::default(),
            &claims,
            &EncodingKey::from_secret(self.jwt_secret.as_bytes()),
        )
        .map_err(|e| AppError::Internal(e.to_string()))?;

        let refresh_claims = Claims {
            exp: now + self.refresh_token_ttl,
            ..claims
        };

        let refresh_token = encode(
            &Header::default(),
            &refresh_claims,
            &EncodingKey::from_secret(self.jwt_secret.as_bytes()),
        )
        .map_err(|e| AppError::Internal(e.to_string()))?;

        Ok(LoginRes {
            access_token,
            refresh_token,
            expires_in: self.access_token_ttl,
        })
    }

    pub fn validate_token(&self, token: &str) -> Result<Claims, AppError> {
        let token_data = decode::<Claims>(
            token,
            &DecodingKey::from_secret(self.jwt_secret.as_bytes()),
            &Validation::default(),
        )
        .map_err(|e| AppError::Unauthorized(e.to_string()))?;

        Ok(token_data.claims)
    }

    // --- Password utilities ---

    fn hash_password(password: &str) -> Result<String, AppError> {
        let salt = SaltString::generate(&mut OsRng);
        Argon2::default()
            .hash_password(password.as_bytes(), &salt)
            .map(|h| h.to_string())
            .map_err(|e| AppError::Internal(e.to_string()))
    }

    fn verify_password(input: &str, stored: &str) -> Result<bool, AppError> {
        // Try argon2 first (new format)
        if let Ok(parsed) = PasswordHash::new(stored) {
            let valid = Argon2::default()
                .verify_password(input.as_bytes(), &parsed)
                .is_ok();
            return Ok(valid);
        }

        // Try legacy leanote MD5+salt format: md5(password + salt)
        if stored.contains(":") {
            let parts: Vec<&str> = stored.splitn(2, ':').collect();
            if parts.len() == 2 {
                let salt = parts[0];
                let hash = parts[1];
                let input_hash = format!("{:x}", Md5::digest(format!("{}{}", input, salt)));
                return Ok(input_hash == hash);
            }
        }

        Ok(false)
    }

    fn is_legacy_hash(stored: &str) -> bool {
        // Argon2 hashes start with "$argon2"
        !stored.starts_with("$argon2")
    }

    fn upgrade_legacy_password(password: &str) -> Result<Option<String>, AppError> {
        let new_hash = Self::hash_password(password)?;
        Ok(Some(new_hash))
    }
}