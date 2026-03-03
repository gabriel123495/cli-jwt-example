use chrono::{Utc, Duration};
use serde::{Deserialize, Serialize};
use jsonwebtoken::{ EncodingKey, DecodingKey, Header, Validation, Algorithm, encode, decode };

#[derive(Debug, Serialize, Deserialize)]
struct Claims {
    custom_claim: String,
    iss: String,
    sub: String,
    aud: String,
    exp: u64,
}

impl Claims {
    fn new() -> Self {
        let exp_time = Utc::now()
            .checked_add_signed(Duration::hours(1))
            .expect("tempo inválido")
            .timestamp() as u64;

        Self {
            custom_claim: "valor_custom".to_owned(),
            iss: "https://www.example.com".to_owned(),
            sub: "user".to_owned(),
            aud: "final_user".to_owned(),
            exp: exp_time,
        }
    }
}

fn main() {
    let claims = Claims::new();

    let header = Header::new(Algorithm::HS256);
    let secret = "jwt";

    let token = encode(
        &header,
        &claims,
        &EncodingKey::from_secret(secret.as_bytes()),
    ).unwrap();

    println!("Token gerado:\n{}\n", token);

    let mut validation = Validation::new(Algorithm::HS256);
    validation.set_audience(&["final_user"]);

    let decoded = decode::<Claims>(
        &token,
        &DecodingKey::from_secret(secret.as_bytes()),
        &validation,
    ).unwrap();

    println!("Claims decodificadas:\n{:?}", decoded.claims);
}
