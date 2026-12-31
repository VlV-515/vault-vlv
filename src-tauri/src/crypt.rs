//! Encryption. One random key seals the whole vault. That key is stored only sealed, once with the
//! master password and once with the recovery key. Neither of the two is ever stored.

use crate::error::{AppError, Result};
use argon2::{Algorithm, Argon2, Params, Version};
use base64::{Engine, engine::general_purpose::STANDARD};
use chacha20poly1305::aead::{Aead, KeyInit, Payload};
use chacha20poly1305::{XChaCha20Poly1305, XNonce};
use serde::{Deserialize, Serialize};
use zeroize::Zeroizing;

pub const SHORTEST: usize = 10;
const NONCE: usize = 24;
/// 64 MB and 3 passes: about a tenth of a second here, and expensive to try millions of times.
const MEMORY: u32 = 64 * 1024;
const PASSES: u32 = 3;
/// Without the letters that look like others.
const LETTERS: &[u8; 32] = b"0123456789ABCDEFGHJKMNPQRSTVWXYZ";

/// The key while the vault is open. Erased from memory when dropped.
pub struct Key(Zeroizing<[u8; 32]>);

#[derive(Debug, Clone, Serialize, Deserialize)]
struct Sealed {
    salt: String,
    key: String,
    memory: u32,
    passes: u32,
}

/// What is stored of the password.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Lock {
    password: Sealed,
    recovery: Sealed,
}

fn wrong() -> AppError {
    AppError::new("password", "")
}

fn damaged() -> AppError {
    AppError::new("damaged", "")
}

fn random<const N: usize>() -> Result<[u8; N]> {
    let mut bytes = [0; N];
    getrandom::fill(&mut bytes).map_err(|error| AppError::new("store", error.to_string()))?;
    Ok(bytes)
}

fn stretch(secret: &str, salt: &[u8], memory: u32, passes: u32) -> Result<Key> {
    // These numbers can come from a file made by someone else.
    if !(8 * 1024..=1024 * 1024).contains(&memory) || !(1..=16).contains(&passes) {
        return Err(damaged());
    }
    let mut key = Zeroizing::new([0; 32]);
    let params = Params::new(memory, passes, 1, Some(32)).map_err(|_| damaged())?;
    Argon2::new(Algorithm::Argon2id, Version::V0x13, params)
        .hash_password_into(secret.as_bytes(), salt, key.as_mut())
        .map_err(|_| damaged())?;
    Ok(Key(key))
}

impl Sealed {
    fn new(key: &Key, secret: &str) -> Result<Self> {
        let salt = random::<16>()?;
        let sealed = stretch(secret, &salt, MEMORY, PASSES)?.seal(key.0.as_ref(), "key")?;
        Ok(Self { salt: STANDARD.encode(salt), key: STANDARD.encode(sealed), memory: MEMORY, passes: PASSES })
    }

    fn open(&self, secret: &str) -> Result<Key> {
        let read = |text: &str| STANDARD.decode(text).map_err(|_| damaged());
        let plain = stretch(secret, &read(&self.salt)?, self.memory, self.passes)?.open(&read(&self.key)?, "key").map_err(|_| wrong())?;
        Ok(Key(Zeroizing::new(plain.as_slice().try_into().map_err(|_| damaged())?)))
    }
}

impl Key {
    pub fn new() -> Result<Self> {
        Ok(Self(Zeroizing::new(random()?)))
    }

    /// To keep the key of an attachment inside the vault.
    pub fn to_text(&self) -> Zeroizing<String> {
        Zeroizing::new(STANDARD.encode(self.0.as_ref()))
    }

    pub fn from_text(text: &str) -> Result<Self> {
        let bytes = Zeroizing::new(STANDARD.decode(text).map_err(|_| damaged())?);
        Ok(Self(Zeroizing::new(bytes.as_slice().try_into().map_err(|_| damaged())?)))
    }

    fn cipher(&self) -> XChaCha20Poly1305 {
        XChaCha20Poly1305::new(&(*self.0).into())
    }

    /// `about` says what it is, so one thing cannot be read as another.
    pub fn seal(&self, plain: &[u8], about: &str) -> Result<Vec<u8>> {
        let nonce = random::<NONCE>()?;
        let payload = Payload { msg: plain, aad: about.as_bytes() };
        let sealed = self.cipher().encrypt(&XNonce::from(nonce), payload).map_err(|_| damaged())?;
        Ok([&nonce[..], &sealed].concat())
    }

    pub fn open(&self, sealed: &[u8], about: &str) -> Result<Zeroizing<Vec<u8>>> {
        let (nonce, msg) = sealed.split_first_chunk::<NONCE>().ok_or_else(damaged)?;
        let payload = Payload { msg, aad: about.as_bytes() };
        Ok(Zeroizing::new(self.cipher().decrypt(&XNonce::from(*nonce), payload).map_err(|_| damaged())?))
    }
}

fn check(password: &str) -> Result<()> {
    if password.chars().count() < SHORTEST { Err(AppError::new("short", "")) } else { Ok(()) }
}

/// 160 random bits, in 8 groups of 4.
fn new_recovery() -> Result<String> {
    let bits = random::<20>()?.iter().fold(String::new(), |bits, byte| bits + &format!("{byte:08b}"));
    let letters: Vec<u8> = (0..32).map(|i| LETTERS[usize::from_str_radix(&bits[i * 5..i * 5 + 5], 2).unwrap_or(0)]).collect();
    Ok(letters.chunks(4).map(|group| String::from_utf8_lossy(group).into_owned()).collect::<Vec<_>>().join("-"))
}

/// The recovery key as it was made, however it was typed.
fn tidy(recovery: &str) -> String {
    let letter = |c: char| match c.to_ascii_uppercase() {
        'O' => '0',
        'I' | 'L' => '1',
        c => c,
    };
    recovery.chars().filter(char::is_ascii_alphanumeric).map(letter).collect()
}

impl Lock {
    /// Also returns the recovery key, to show it once.
    pub fn new(password: &str) -> Result<(Self, Key, String)> {
        check(password)?;
        let key = Key::new()?;
        let recovery = new_recovery()?;
        let lock = Self {
            password: Sealed::new(&key, password)?,
            recovery: Sealed::new(&key, &tidy(&recovery))?,
        };
        Ok((lock, key, recovery))
    }

    /// With the password, or with the recovery key. Says whether it was the recovery key.
    pub fn open(&self, secret: &str) -> Result<(Key, bool)> {
        let typed = Zeroizing::new(tidy(secret));
        match self.password.open(secret) {
            Err(error) if error.code == "password" && typed.len() == 32 => Ok((self.recovery.open(&typed)?, true)),
            other => Ok((other?, false)),
        }
    }

    /// Only the password, to confirm who is there.
    pub fn check(&self, password: &str) -> Result<()> {
        self.password.open(password).map(|_| ())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn opens_with_the_password_or_the_recovery_key() {
        let (lock, key, recovery) = Lock::new("fictional one").unwrap();
        let sealed = key.seal("canción".as_bytes(), "text").unwrap();
        let read = |secret: &str| lock.open(secret).and_then(|(key, with)| Ok((key.open(&sealed, "text")?.to_vec(), with)));
        assert_eq!(read("fictional one").unwrap(), ("canción".as_bytes().to_vec(), false));
        assert_eq!(read(&recovery).unwrap(), ("canción".as_bytes().to_vec(), true));
        assert!(read(&recovery.to_lowercase().replace('-', " ").replace('0', "o")).is_ok());
        assert_eq!(read("fictional two").unwrap_err().code, "password");
        assert!(lock.check("fictional one").is_ok() && lock.check(&recovery).is_err());
        assert_eq!(Lock::new("short").err().unwrap().code, "short");
    }

    #[test]
    fn what_was_changed_does_not_open() {
        let (lock, key, _) = Lock::new("fictional one").unwrap();
        let mut sealed = key.seal(b"text", "text").unwrap();
        assert!(key.open(&sealed, "file").is_err() && key.open(b"no", "text").is_err());
        assert_ne!(sealed, key.seal(b"text", "text").unwrap());
        *sealed.last_mut().unwrap() ^= 1;
        assert_eq!(key.open(&sealed, "text").err().unwrap().code, "damaged");
        let stored = serde_json::to_string(&lock).unwrap();
        let huge: Lock = serde_json::from_str(&stored.replace("65536", "4000000000")).unwrap();
        assert_eq!(huge.open("fictional one").err().unwrap().code, "damaged");
    }

    #[test]
    fn a_key_goes_to_text_and_back() {
        let key = Key::new().unwrap();
        let sealed = key.seal(b"text", "text").unwrap();
        assert_eq!(Key::from_text(&key.to_text()).unwrap().open(&sealed, "text").unwrap().as_slice(), b"text");
        assert!(Key::from_text("no").is_err());
    }
}
