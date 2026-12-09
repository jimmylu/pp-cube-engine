//! The session and the login state, as cookies the gateway alone can read.
//!
//! A cookie's value is `base64url(nonce ‖ sealed)`, where the sealed text is
//! the JSON of the session, encrypted and authenticated with the gateway's
//! key, and the cookie's name is the additional data: a login cookie cannot be
//! presented as a session. Nothing is kept on the server, so every replica
//! with the key reads every session, and a new key ends them all.

use std::time::{SystemTime, UNIX_EPOCH};

use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use base64::Engine as _;
use ring::aead::{Aad, LessSafeKey, Nonce, UnboundKey, CHACHA20_POLY1305, NONCE_LEN};
use ring::rand::{SecureRandom, SystemRandom};
use serde::{de::DeserializeOwned, Deserialize, Serialize};

/// The name of the session cookie. The `__Host-` prefix makes a browser
/// accept it only over HTTPS, from this host, for the whole origin.
pub const SESSION_COOKIE: &str = "__Host-ppcube-session";
/// The name of the cookie that holds a login in progress.
pub const LOGIN_COOKIE: &str = "__Host-ppcube-login";
/// How long a login may take, in seconds.
pub const LOGIN_SECONDS: u64 = 600;

/// The key a gateway seals cookies with.
pub struct Key {
    key: LessSafeKey,
    random: SystemRandom,
}

impl Key {
    /// From the text of the key file: at least 32 characters once trimmed,
    /// hashed to the 32 bytes the cipher takes.
    pub fn from_text(text: &str) -> Result<Self, &'static str> {
        let text = text.trim();
        if text.chars().count() < 32 {
            return Err("the session key is at least 32 characters");
        }
        let digest = ring::digest::digest(&ring::digest::SHA256, text.as_bytes());
        let key = UnboundKey::new(&CHACHA20_POLY1305, digest.as_ref())
            .map_err(|_| "the session key could not be made")?;
        Ok(Key {
            key: LessSafeKey::new(key),
            random: SystemRandom::new(),
        })
    }

    /// A random text safe for a URL and a cookie: 32 bytes, base64url.
    pub fn random(&self) -> String {
        let mut bytes = [0u8; 32];
        self.random
            .fill(&mut bytes)
            .expect("the system's random source answers");
        URL_SAFE_NO_PAD.encode(bytes)
    }

    /// `value` sealed under `name`, as a cookie's value.
    pub fn seal<T: Serialize>(&self, name: &str, value: &T) -> String {
        let mut nonce = [0u8; NONCE_LEN];
        self.random
            .fill(&mut nonce)
            .expect("the system's random source answers");
        let mut text = serde_json::to_vec(value).expect("a session serializes");
        self.key
            .seal_in_place_append_tag(
                Nonce::assume_unique_for_key(nonce),
                Aad::from(name.as_bytes()),
                &mut text,
            )
            .expect("sealing a short text succeeds");
        let mut out = nonce.to_vec();
        out.extend_from_slice(&text);
        URL_SAFE_NO_PAD.encode(out)
    }

    /// What a cookie's value holds, if it was sealed under `name` with this key.
    pub fn open<T: DeserializeOwned>(&self, name: &str, value: &str) -> Option<T> {
        let mut bytes = URL_SAFE_NO_PAD.decode(value).ok()?;
        if bytes.len() <= NONCE_LEN {
            return None;
        }
        let text = bytes.split_off(NONCE_LEN);
        let nonce = Nonce::try_assume_unique_for_key(&bytes).ok()?;
        let mut text = text;
        let plain = self
            .key
            .open_in_place(nonce, Aad::from(name.as_bytes()), &mut text)
            .ok()?;
        serde_json::from_slice(plain).ok()
    }
}

/// Who is signed in, and for how long.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Session {
    /// The provider's subject.
    pub sub: String,
    /// What the pages show for the person.
    pub name: String,
    /// The provider that identified the person.
    pub iss: String,
    /// When the session was issued, seconds since the epoch.
    pub iat: u64,
    /// When it ends.
    pub exp: u64,
}

impl Session {
    pub fn is_live(&self, now: u64) -> bool {
        now < self.exp
    }

    /// The session as the pages read it.
    pub fn as_json(&self) -> serde_json::Value {
        serde_json::json!({
            "subject": self.sub,
            "name": self.name,
            "issuer": self.iss,
            "issued_at": iso8601(self.iat),
            "ends_at": iso8601(self.exp),
        })
    }
}

/// A login in progress: what the callback has to be checked against.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Login {
    pub state: String,
    pub nonce: String,
    pub verifier: String,
    pub exp: u64,
}

/// Seconds since the epoch.
pub fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

/// Seconds since the epoch as `2026-12-09T10:00:00Z`.
pub fn iso8601(seconds: u64) -> String {
    let days = (seconds / 86_400) as i64;
    let rest = seconds % 86_400;
    // Howard Hinnant's civil-from-days.
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = if m <= 2 { y + 1 } else { y };
    format!(
        "{y:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}Z",
        rest / 3_600,
        rest % 3_600 / 60,
        rest % 60
    )
}

/// A `Set-Cookie` value that writes `value` under `name` for `max_age` seconds.
pub fn set_cookie(name: &str, value: &str, max_age: u64) -> String {
    format!("{name}={value}; Path=/; Max-Age={max_age}; Secure; HttpOnly; SameSite=Lax")
}

/// A `Set-Cookie` value that clears `name`.
pub fn clear_cookie(name: &str) -> String {
    format!("{name}=; Path=/; Max-Age=0; Secure; HttpOnly; SameSite=Lax")
}

/// The value of `name` in a `Cookie` header.
pub fn cookie_value<'a>(header: &'a str, name: &str) -> Option<&'a str> {
    header.split(';').find_map(|pair| {
        let (key, value) = pair.trim().split_once('=')?;
        (key == name).then_some(value)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn key(text: &str) -> Key {
        Key::from_text(text).unwrap()
    }

    fn session() -> Session {
        Session {
            sub: "person-1".to_owned(),
            name: "A Person".to_owned(),
            iss: "https://issuer.example".to_owned(),
            iat: 1_765_000_000,
            exp: 1_765_028_800,
        }
    }

    // scenario: P2-GW-002
    #[test]
    fn a_session_round_trips_under_its_key_and_name_only() {
        let k = key("a-session-key-of-thirty-two-characters-or-more");
        let sealed = k.seal(SESSION_COOKIE, &session());
        assert_eq!(k.open::<Session>(SESSION_COOKIE, &sealed), Some(session()));
        // Another name, another key, a changed text, a short text: nothing.
        assert_eq!(k.open::<Session>(LOGIN_COOKIE, &sealed), None);
        let other = key("another-session-key-of-thirty-two-characters");
        assert_eq!(other.open::<Session>(SESSION_COOKIE, &sealed), None);
        let mut changed = sealed.clone();
        let last = changed.pop().unwrap();
        changed.push(if last == 'A' { 'B' } else { 'A' });
        assert_eq!(k.open::<Session>(SESSION_COOKIE, &changed), None);
        assert_eq!(k.open::<Session>(SESSION_COOKIE, "AAAA"), None);
        assert_eq!(k.open::<Session>(SESSION_COOKIE, "not base64!"), None);
        // Two seals of the same session differ: the nonce is fresh.
        assert_ne!(sealed, k.seal(SESSION_COOKIE, &session()));
        assert!(Key::from_text("short").is_err());
    }

    #[test]
    fn times_read_as_iso_8601() {
        assert_eq!(iso8601(0), "1970-01-01T00:00:00Z");
        assert_eq!(iso8601(1_765_000_000), "2025-12-06T05:46:40Z");
        assert_eq!(iso8601(951_782_400), "2000-02-29T00:00:00Z");
        let s = session();
        assert_eq!(s.as_json()["issued_at"], "2025-12-06T05:46:40Z");
        assert!(s.is_live(s.exp - 1) && !s.is_live(s.exp));
    }

    #[test]
    fn cookies_are_written_and_read() {
        assert_eq!(
            set_cookie("c", "v", 60),
            "c=v; Path=/; Max-Age=60; Secure; HttpOnly; SameSite=Lax"
        );
        assert!(clear_cookie("c").starts_with("c=; Path=/; Max-Age=0;"));
        assert_eq!(cookie_value("a=1; c=v; d=4", "c"), Some("v"));
        assert_eq!(cookie_value("a=1", "c"), None);
    }
}
