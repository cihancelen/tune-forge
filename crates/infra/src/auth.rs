use jsonwebtoken::{decode, encode, Algorithm, DecodingKey, EncodingKey, Header, Validation};
use argon2::{Argon2, PasswordHash, PasswordHasher, PasswordVerifier};
use argon2::password_hash::{rand_core::OsRng, SaltString};
use time::{Duration, OffsetDateTime};
use uuid::Uuid;
use common::{AppError, Result, UserId, Claims};

pub struct AuthService {
    encoding_key: EncodingKey,
    decoding_key: DecodingKey,
    argon2: Argon2<'static>,
}

impl AuthService {
    pub fn new(jwt_secret: &str) -> Self {
        let encoding_key = EncodingKey::from_secret(jwt_secret.as_ref());
        let decoding_key = DecodingKey::from_secret(jwt_secret.as_ref());
        let argon2 = Argon2::default();
        
        Self {
            encoding_key,
            decoding_key,
            argon2,
        }
    }
    
    pub fn hash_password(&self, password: &str) -> Result<String> {
        let salt = SaltString::generate(&mut OsRng);
        let password_hash = self.argon2
            .hash_password(password.as_bytes(), &salt)
            .map_err(|e| AppError::Argon2(e))?;
        
        Ok(password_hash.to_string())
    }
    
    pub fn verify_password(&self, password: &str, hash: &str) -> Result<bool> {
        let parsed_hash = PasswordHash::new(hash)
            .map_err(|e| AppError::Argon2(e))?;
        
        let is_valid = self.argon2
            .verify_password(password.as_bytes(), &parsed_hash)
            .is_ok();
        
        Ok(is_valid)
    }
    
    pub fn generate_token(&self, user_id: UserId, expiry_hours: u64) -> Result<String> {
        let now = OffsetDateTime::now_utc();
        let exp = now + Duration::hours(expiry_hours as i64);
        
        let claims = Claims {
            sub: user_id.0.to_string(),
            exp: exp.unix_timestamp(),
            iat: now.unix_timestamp(),
        };
        
        let token = encode(&Header::default(), &claims, &self.encoding_key)
            .map_err(|e| AppError::Jwt(e))?;
        
        Ok(token)
    }
    
    pub fn verify_token(&self, token: &str) -> Result<Claims> {
        let validation = Validation::new(Algorithm::HS256);
        let token_data = decode::<Claims>(token, &self.decoding_key, &validation)
            .map_err(|e| AppError::Jwt(e))?;
        
        Ok(token_data.claims)
    }
    
    pub fn extract_user_id_from_token(&self, token: &str) -> Result<UserId> {
        let claims = self.verify_token(token)?;
        let user_id = Uuid::parse_str(&claims.sub)
            .map_err(|_| AppError::authentication("Invalid user ID in token"))?;
        
        Ok(UserId(user_id))
    }
}
