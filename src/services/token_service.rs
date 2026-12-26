use std::time::{SystemTime, UNIX_EPOCH};

use jsonwebtoken::{DecodingKey, EncodingKey, Header, Validation, decode, encode};
use serde::{Deserialize, Serialize};
use uuid::serde::bytes;

pub const SECRET: &str = "MY_SECRET_KEY";

pub struct TokenService;

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct AccessClaims {
    pub sub: String, // user_id
    pub exp: usize,
    pub iat: usize,
    pub typ: String, // "access"
}


impl TokenService {

pub fn new() -> Self {
        Self
    }


pub fn sign_access_token(
    &self,
    user_id: &str,
    //secret: &[u8],
 //   ttl_secs: u64,
) -> Result<String, jsonwebtoken::errors::Error> {
    let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_secs() as usize;
    let claims = AccessClaims {
        sub: user_id.to_string(),
        iat: now,
        exp: now + 30 as usize,
        typ: "access".to_string(),
    };
    encode(&Header::default(), &claims, &EncodingKey::from_secret(String::from(SECRET).as_bytes()).unwrap())
}

pub fn verify_access_token(
    &self,
    token: &str,
  //  secret: &[u8],
) -> Result<AccessClaims, jsonwebtoken::errors::Error> {
    let mut validation = Validation::default();
    validation.validate_exp = true;
    let data = decode::<AccessClaims>(token, &DecodingKey::from_secret(String::from(SECRET).as_bytes()).unwrap(), &validation)?;
    Ok(data.claims)
}
}