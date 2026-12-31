use std::{io, ptr, slice};

use windows_sys::Win32::{
    Foundation::LocalFree,
    Security::Cryptography::{
        CRYPT_INTEGER_BLOB, CRYPTPROTECT_UI_FORBIDDEN, CryptProtectData, CryptUnprotectData,
    },
};

use zeroize::{Zeroize, Zeroizing};

pub const MAX_SECRET_BYTES: usize = 64 * 1024;
pub const MAX_PROTECTED_BYTES: usize = 128 * 1024;

const APPLICATION_CONTEXT: &[u8] = b"Edunex.Windows.SecretProtection.v1";

fn invalid_data(message: &'static str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, message)
}

fn validate_input(input: &[u8], maximum: usize) -> io::Result<()> {
    if input.is_empty() {
        return Err(invalid_data("Empty secret"));
    }

    if input.len() > maximum {
        return Err(invalid_data("Secret exceeds size limit"));
    }

    Ok(())
}

fn blob(input: &[u8]) -> CRYPT_INTEGER_BLOB {
    CRYPT_INTEGER_BLOB {
        cbData: input.len() as u32,
        pbData: input.as_ptr().cast_mut(),
    }
}

/// Owns memory allocated by Windows DPAPI.
///
/// Sensitive output is cleared before LocalFree.
struct OwnedBlob {
    inner: CRYPT_INTEGER_BLOB,
}

impl OwnedBlob {
    fn new() -> Self {
        Self {
            inner: CRYPT_INTEGER_BLOB {
                cbData: 0,
                pbData: ptr::null_mut(),
            },
        }
    }

    fn as_mut_ptr(&mut self) -> *mut CRYPT_INTEGER_BLOB {
        &mut self.inner
    }

    fn bytes(&self) -> io::Result<&[u8]> {
        if self.inner.pbData.is_null() || self.inner.cbData == 0 {
            return Err(invalid_data("DPAPI returned empty output"));
        }

        // SAFETY: DPAPI owns a valid allocation of cbData
        // bytes until this wrapper releases it.
        Ok(unsafe { slice::from_raw_parts(self.inner.pbData, self.inner.cbData as usize) })
    }
}

impl Drop for OwnedBlob {
    fn drop(&mut self) {
        if !self.inner.pbData.is_null() {
            // SAFETY: the allocation belongs to this wrapper
            // and is released exactly once using LocalFree.
            unsafe {
                if self.inner.cbData != 0 {
                    slice::from_raw_parts_mut(self.inner.pbData, self.inner.cbData as usize)
                        .zeroize();
                }

                LocalFree(self.inner.pbData.cast());
            }
        }
    }
}

/// Protects data using Windows user-scoped DPAPI.
///
/// This is intended for development and user-scoped
/// credentials. It does not replace service isolation
/// or protected filesystem permissions.
pub fn protect_secret(secret: &[u8]) -> io::Result<Vec<u8>> {
    validate_input(secret, MAX_SECRET_BYTES)?;

    let input = blob(secret);
    let entropy = blob(APPLICATION_CONTEXT);
    let mut output = OwnedBlob::new();

    // SAFETY: all input buffers remain valid for the
    // duration of the call. DPAPI allocates the output.
    let success = unsafe {
        CryptProtectData(
            &input,
            ptr::null(),
            &entropy,
            ptr::null(),
            ptr::null(),
            CRYPTPROTECT_UI_FORBIDDEN,
            output.as_mut_ptr(),
        )
    };

    if success == 0 {
        return Err(io::Error::last_os_error());
    }

    let protected = output.bytes()?;

    validate_input(protected, MAX_PROTECTED_BYTES)?;

    Ok(protected.to_vec())
}

/// Restores data protected by the same Windows user
/// and application context.
pub fn unprotect_secret(protected: &[u8]) -> io::Result<Zeroizing<Vec<u8>>> {
    validate_input(protected, MAX_PROTECTED_BYTES)?;

    let input = blob(protected);
    let entropy = blob(APPLICATION_CONTEXT);
    let mut output = OwnedBlob::new();

    // SAFETY: all input buffers remain valid for the
    // duration of the call. DPAPI allocates the output.
    let success = unsafe {
        CryptUnprotectData(
            &input,
            ptr::null_mut(),
            &entropy,
            ptr::null(),
            ptr::null(),
            CRYPTPROTECT_UI_FORBIDDEN,
            output.as_mut_ptr(),
        )
    };

    if success == 0 {
        return Err(io::Error::last_os_error());
    }

    let secret = output.bytes()?;

    validate_input(secret, MAX_SECRET_BYTES)?;

    Ok(Zeroizing::new(secret.to_vec()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn secret_round_trip() {
        let secret = b"Edunex laboratory credential";

        let protected = protect_secret(secret).unwrap();

        let restored = unprotect_secret(&protected).unwrap();

        assert_eq!(restored.as_slice(), secret);
    }

    #[test]
    fn protected_data_differs_from_plaintext() {
        let secret = b"Private key laboratory sample";

        let protected = protect_secret(secret).unwrap();

        assert_ne!(protected.as_slice(), secret);

        assert!(
            !protected
                .windows(secret.len())
                .any(|window| window == secret)
        );
    }

    #[test]
    fn repeated_protection_uses_distinct_ciphertext() {
        let secret = b"Same laboratory secret";

        let first = protect_secret(secret).unwrap();
        let second = protect_secret(secret).unwrap();

        assert_ne!(first, second);
    }

    #[test]
    fn binary_secrets_are_preserved() {
        let secret = (0..=255u8).collect::<Vec<_>>();

        let protected = protect_secret(&secret).unwrap();

        let restored = unprotect_secret(&protected).unwrap();

        assert_eq!(restored.as_slice(), secret.as_slice());
    }

    #[test]
    fn empty_secret_is_rejected() {
        assert!(protect_secret(&[]).is_err());
    }

    #[test]
    fn empty_protected_data_is_rejected() {
        assert!(unprotect_secret(&[]).is_err());
    }

    #[test]
    fn oversized_secret_is_rejected() {
        let secret = vec![0; MAX_SECRET_BYTES + 1];

        assert!(protect_secret(&secret).is_err());
    }

    #[test]
    fn oversized_protected_data_is_rejected() {
        let protected = vec![0; MAX_PROTECTED_BYTES + 1];

        assert!(unprotect_secret(&protected).is_err());
    }

    #[test]
    fn malformed_protected_data_is_rejected() {
        assert!(unprotect_secret(b"not a DPAPI blob").is_err());
    }

    #[test]
    fn truncated_protected_data_is_rejected() {
        let mut protected = protect_secret(b"Laboratory secret").unwrap();

        protected.truncate(protected.len() / 2);

        assert!(unprotect_secret(&protected).is_err());
    }

    #[test]
    fn maximum_secret_size_is_supported() {
        let secret = vec![42; MAX_SECRET_BYTES];

        let protected = protect_secret(&secret).unwrap();

        let restored = unprotect_secret(&protected).unwrap();

        assert_eq!(restored.as_slice(), secret.as_slice());
    }
}
