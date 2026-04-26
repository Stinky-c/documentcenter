use crate::db::DatabaseConnection;
use crate::error::AppError;
use crate::routes::AppRouter;
use axum::Router;
use axum::routing::get;
use diesel::{ExpressionMethods, QueryDsl, RunQueryDsl, insert_into};
use rand::RngExt;
use rand::rngs::ThreadRng;
use sha2::Digest;

pub(crate) fn router() -> AppRouter {
    Router::new().route("/hello", get(get_hello))
}

async fn get_hello() -> &'static str {
    "Hello, World!"
}

fn generate_random_string() -> String {
    const ALPHABET: &[u8; 32] = b"abcdefghijkmnpqrstuvwxyz23456789";
    // TODO: Verify if crypto safe
    let mut bytes = [0u8; 24];
    ThreadRng::default().fill(&mut bytes);

    let mut out = String::with_capacity(24);
    for &b in &bytes {
        let idx = (b >> 3) as usize; // keep top 5 bits => 0..31
        out.push(ALPHABET[idx] as char);
    }
    out
}

async fn create_session(
    DatabaseConnection(mut conn): DatabaseConnection,
) -> Result<SessionWithToken, AppError> {
    let now = time::UtcDateTime::now();
    let id = generate_random_string();
    let secret = generate_random_string();
    let secret_hash = sha2::Sha256::digest(&secret.as_bytes()).0;

    let token = id.clone() + "." + &secret;

    let session = SessionWithToken {
        id,
        secret_hash,
        created_at: now,
        token,
    };

    {
        use crate::schema::sessions::dsl::*;
        insert_into(sessions)
            .values()
            .execute(conn)
            .await?;
    }

    Ok(session)
}

struct Session {
    id: String,
    secret_hash: [u8; 32],
    created_at: time::UtcDateTime,
}

struct SessionWithToken {
    id: String,
    secret_hash: [u8; 32],
    created_at: time::UtcDateTime,
    token: String,
}

impl From<SessionWithToken> for Session {
    fn from(value: SessionWithToken) -> Self {
        Self {
            id: value.id,
            secret_hash: value.secret_hash,
            created_at: value.created_at,
        }
    }
}
