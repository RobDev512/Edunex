//! Password hashing and verification for Edunex.

use argon2::{
    Algorithm, Argon2, Params, Version,
    password_hash::{
        Error as HashError, PasswordHash, PasswordHasher, PasswordVerifier, SaltString,
        rand_core::OsRng,
    },
};

use std::fmt;

const MEMORY_KIB: u32 = 65_536;
const ITERATIONS: u32 = 3;
const PARALLELISM: u32 = 1;

pub const MIN_PASSWORD_CHARS: usize = 12;
pub const MAX_PASSWORD_BYTES: usize = 256;

#[derive(Debug, PartialEq, Eq)]
pub enum PasswordError {
    TooShort,
    TooLong,
    InvalidHash,
    HashingFailed,
}

impl fmt::Display for PasswordError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::TooShort => write!(f, "Password too short"),
            Self::TooLong => write!(f, "Password too long"),
            Self::InvalidHash => write!(f, "Invalid password hash"),
            Self::HashingFailed => write!(f, "Password hashing failed"),
        }
    }
}

impl std::error::Error for PasswordError {}

fn algorithm() -> Result<Argon2<'static>, PasswordError> {
    let params = Params::new(MEMORY_KIB, ITERATIONS, PARALLELISM, None)
        .map_err(|_| PasswordError::HashingFailed)?;

    Ok(Argon2::new(Algorithm::Argon2id, Version::V0x13, params))
}

pub fn validate_password(password: &str) -> Result<(), PasswordError> {
    if password.len() > MAX_PASSWORD_BYTES {
        return Err(PasswordError::TooLong);
    }

    if password.chars().count() < MIN_PASSWORD_CHARS {
        return Err(PasswordError::TooShort);
    }

    Ok(())
}

pub fn hash_password(password: &str) -> Result<String, PasswordError> {
    validate_password(password)?;

    let salt = SaltString::generate(&mut OsRng);

    algorithm()?
        .hash_password(password.as_bytes(), &salt)
        .map(|hash| hash.to_string())
        .map_err(|_| PasswordError::HashingFailed)
}

pub fn verify_password(password: &str, encoded_hash: &str) -> Result<bool, PasswordError> {
    if password.is_empty() || password.len() > MAX_PASSWORD_BYTES {
        return Ok(false);
    }

    if encoded_hash.len() > 512 {
        return Err(PasswordError::InvalidHash);
    }

    let parsed = PasswordHash::new(encoded_hash).map_err(|_| PasswordError::InvalidHash)?;

    if parsed.algorithm.as_str() != "argon2id"
        || parsed.version != Some(19)
        || parsed.params.get_decimal("m") != Some(MEMORY_KIB)
        || parsed.params.get_decimal("t") != Some(ITERATIONS)
        || parsed.params.get_decimal("p") != Some(PARALLELISM)
    {
        return Err(PasswordError::InvalidHash);
    }

    match algorithm()?.verify_password(password.as_bytes(), &parsed) {
        Ok(()) => Ok(true),

        Err(HashError::Password) => Ok(false),

        Err(_) => Err(PasswordError::InvalidHash),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEST_PASSWORD: &str = "Edunex-test-password-2026";

    #[test]
    fn correct_password_is_accepted() {
        let hash = hash_password(TEST_PASSWORD).unwrap();

        assert!(verify_password(TEST_PASSWORD, &hash).unwrap());
    }

    #[test]
    fn incorrect_password_is_rejected() {
        let hash = hash_password(TEST_PASSWORD).unwrap();

        assert!(!verify_password("Incorrect-password", &hash).unwrap());
    }

    #[test]
    fn hashes_use_different_salts() {
        let first = hash_password(TEST_PASSWORD).unwrap();
        let second = hash_password(TEST_PASSWORD).unwrap();

        assert_ne!(first, second);
    }

    #[test]
    fn short_password_is_rejected() {
        assert_eq!(hash_password("123"), Err(PasswordError::TooShort));
    }

    #[test]
    fn excessive_password_is_rejected() {
        let password = "a".repeat(MAX_PASSWORD_BYTES + 1);

        assert_eq!(hash_password(&password), Err(PasswordError::TooLong));
    }

    #[test]
    fn invalid_hash_is_rejected() {
        assert_eq!(
            verify_password(TEST_PASSWORD, "invalid-hash"),
            Err(PasswordError::InvalidHash)
        );
    }

    #[test]
    fn modified_parameters_are_rejected() {
        let hash = hash_password(TEST_PASSWORD).unwrap();

        let modified = hash.replace("m=65536", "m=999999999");

        assert_eq!(
            verify_password(TEST_PASSWORD, &modified),
            Err(PasswordError::InvalidHash)
        );
    }

    #[test]
    fn empty_password_is_rejected() {
        let hash = hash_password(TEST_PASSWORD).unwrap();

        assert!(!verify_password("", &hash).unwrap());
    }
}

#[cfg(windows)]
pub mod windows_protection;
