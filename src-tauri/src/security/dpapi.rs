//! Windows DPAPI (current-user scope) wrapper.

use zeroize::Zeroizing;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DpapiError {
    ProtectFailed,
    UnprotectFailed,
    Unsupported,
}

/// Application-specific entropy: domain separation only (not a secret).
const ENTROPY: &[u8] = b"ZeroConflictTranslator/secrets/v1";

#[cfg(windows)]
mod imp {
    use super::{DpapiError, ENTROPY};
    use windows::Win32::Foundation::{HLOCAL, LocalFree};
    use windows::Win32::Security::Cryptography::{
        CRYPT_INTEGER_BLOB, CRYPTPROTECT_UI_FORBIDDEN, CryptProtectData, CryptUnprotectData,
    };
    use windows::core::PCWSTR;
    use zeroize::{Zeroize, Zeroizing};

    fn blob(data: &[u8]) -> CRYPT_INTEGER_BLOB {
        CRYPT_INTEGER_BLOB { cbData: data.len() as u32, pbData: data.as_ptr() as *mut u8 }
    }

    /// Copy the OS-allocated output blob and free it (zeroizing first when secret).
    unsafe fn take_blob(out: &mut CRYPT_INTEGER_BLOB, wipe: bool) -> Vec<u8> {
        if out.pbData.is_null() {
            return Vec::new();
        }
        let slice = unsafe { std::slice::from_raw_parts_mut(out.pbData, out.cbData as usize) };
        let v = slice.to_vec();
        if wipe {
            slice.zeroize();
        }
        unsafe {
            let _ = LocalFree(Some(HLOCAL(out.pbData.cast())));
        }
        out.pbData = std::ptr::null_mut();
        out.cbData = 0;
        v
    }

    pub fn protect(plain: &[u8]) -> Result<Vec<u8>, DpapiError> {
        let input = blob(plain);
        let entropy = blob(ENTROPY);
        let mut out = CRYPT_INTEGER_BLOB::default();
        unsafe {
            CryptProtectData(
                &input,
                PCWSTR::null(),
                Some(&entropy),
                None,
                None,
                CRYPTPROTECT_UI_FORBIDDEN,
                &mut out,
            )
            .map_err(|_| DpapiError::ProtectFailed)?;
            Ok(take_blob(&mut out, false))
        }
    }

    pub fn unprotect(cipher: &[u8]) -> Result<Zeroizing<Vec<u8>>, DpapiError> {
        let input = blob(cipher);
        let entropy = blob(ENTROPY);
        let mut out = CRYPT_INTEGER_BLOB::default();
        unsafe {
            CryptUnprotectData(
                &input,
                None,
                Some(&entropy),
                None,
                None,
                CRYPTPROTECT_UI_FORBIDDEN,
                &mut out,
            )
            .map_err(|_| DpapiError::UnprotectFailed)?;
            Ok(Zeroizing::new(take_blob(&mut out, true)))
        }
    }
}

/// Encrypt `plain` for the current Windows user.
pub fn protect(plain: &[u8]) -> Result<Vec<u8>, DpapiError> {
    #[cfg(windows)]
    {
        imp::protect(plain)
    }
    #[cfg(not(windows))]
    {
        let _ = plain;
        Err(DpapiError::Unsupported)
    }
}

/// Decrypt a blob produced by [`protect`] for the current Windows user.
pub fn unprotect(cipher: &[u8]) -> Result<Zeroizing<Vec<u8>>, DpapiError> {
    #[cfg(windows)]
    {
        imp::unprotect(cipher)
    }
    #[cfg(not(windows))]
    {
        let _ = cipher;
        Err(DpapiError::Unsupported)
    }
}

#[cfg(all(test, windows))]
mod tests {
    use super::*;

    #[test]
    fn roundtrip() {
        let secret = b"sk-test-NOT-A-REAL-KEY-1234567890";
        let enc = protect(secret).unwrap();
        assert!(!enc.windows(secret.len()).any(|w| w == secret), "ciphertext must not contain plaintext");
        let dec = unprotect(&enc).unwrap();
        assert_eq!(dec.as_slice(), secret);
    }

    #[test]
    fn tampered_blob_fails() {
        let mut enc = protect(b"hello").unwrap();
        let last = enc.len() - 1;
        enc[last] ^= 0xFF;
        assert_eq!(unprotect(&enc).unwrap_err(), DpapiError::UnprotectFailed);
        assert_eq!(unprotect(b"garbage").unwrap_err(), DpapiError::UnprotectFailed);
    }
}
