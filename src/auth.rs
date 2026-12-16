use crate::{db, models::Identity};
use argon2::{Argon2, PasswordHash, PasswordHasher, PasswordVerifier, password_hash::SaltString};
use axum::http::{HeaderMap, header};
use postgres::GenericClient;
use rand_core::OsRng;
use sha2::{Digest, Sha256};

pub const SESSION_SECONDS: i64 = 8 * 60 * 60;

pub fn now() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs() as i64
}

pub fn random_token() -> String {
    format!(
        "{}{}",
        uuid::Uuid::new_v4().simple(),
        uuid::Uuid::new_v4().simple()
    )
}

pub fn token_hash(token: &str) -> String {
    format!("{:x}", Sha256::digest(token.as_bytes()))
}

pub fn hash_password(password: &str) -> Result<String, String> {
    Argon2::default()
        .hash_password(password.as_bytes(), &SaltString::generate(&mut OsRng))
        .map(|h| h.to_string())
        .map_err(|_| "Password tidak dapat diproses.".into())
}

pub fn verify_password(password: &str, hash: &str) -> bool {
    PasswordHash::new(hash).ok().is_some_and(|h| {
        Argon2::default()
            .verify_password(password.as_bytes(), &h)
            .is_ok()
    })
}

pub fn cookie_token(headers: &HeaderMap) -> Option<String> {
    headers
        .get(header::COOKIE)?
        .to_str()
        .ok()?
        .split(';')
        .find_map(|part| {
            let (key, value) = part.trim().split_once('=')?;
            (key == "helpdesk_session"
                && value.len() == 64
                && value.bytes().all(|c| c.is_ascii_hexdigit()))
            .then(|| value.to_owned())
        })
}

pub fn cookie(token: &str, secure: bool) -> String {
    format!(
        "helpdesk_session={token}; Path=/; HttpOnly; SameSite=Lax; Max-Age={SESSION_SECONDS}{}",
        if secure { "; Secure" } else { "" }
    )
}

pub fn new_session(
    db: &mut impl GenericClient,
    user_id: Option<i64>,
) -> Result<(String, String), postgres::Error> {
    let token = random_token();
    let csrf = random_token();
    db.execute("DELETE FROM sessions WHERE expires_at<=$1", &[&now()])?;
    db.execute(
        "INSERT INTO sessions(token_hash,user_id,csrf,expires_at) VALUES($1,$2,$3,$4)",
        &[
            &token_hash(&token),
            &user_id,
            &csrf,
            &(now() + SESSION_SECONDS),
        ],
    )?;
    Ok((token, csrf))
}

pub fn session(
    db: &mut impl GenericClient,
    headers: &HeaderMap,
) -> Result<Option<(Option<i64>, String)>, postgres::Error> {
    let Some(token) = cookie_token(headers) else {
        return Ok(None);
    };
    Ok(db
        .query_opt(
            "SELECT user_id,csrf FROM sessions WHERE token_hash=$1 AND expires_at>$2",
            &[&token_hash(&token), &now()],
        )?
        .map(|r| (r.get(0), r.get(1))))
}

pub fn identity(
    db: &mut impl GenericClient,
    headers: &HeaderMap,
) -> Result<Option<Identity>, postgres::Error> {
    let Some((Some(id), csrf)) = session(db, headers)? else {
        return Ok(None);
    };
    let Some(user) = db::user(db, id)?.filter(|u| u.active) else {
        return Ok(None);
    };
    let permissions = db::permissions(db, user.role_id)?;
    Ok(Some(Identity {
        user,
        csrf,
        permissions,
    }))
}

pub fn csrf_matches(expected: &str, actual: &str) -> bool {
    if expected.len() != actual.len() || expected.is_empty() {
        return false;
    }
    expected
        .bytes()
        .zip(actual.bytes())
        .fold(0u8, |acc, (a, b)| acc | (a ^ b))
        == 0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn passwords_and_csrf_are_verified() {
        let hash = hash_password("Example-password!42").unwrap();
        assert!(verify_password("Example-password!42", &hash));
        assert!(!verify_password("wrong", &hash));
        assert!(csrf_matches("abc", "abc"));
        assert!(!csrf_matches("abc", "abd"));
        assert!(!csrf_matches("", ""));
    }
}
