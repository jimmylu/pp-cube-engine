//! Signing in through the organisation's identity provider, by OpenID Connect.
//!
//! The authorization code flow with PKCE. The provider's endpoints and keys
//! are discovered from the issuer and kept; the ID token is verified here,
//! against the provider's published keys, and the provider's own tokens are
//! dropped: the gateway needs nothing of the provider after the callback, and
//! the browser never sees them.
//!
//! Everything here blocks on the network: callers run it off the
//! asynchronous threads.

use std::sync::Mutex;
use std::time::{Duration, Instant};

use base64::engine::general_purpose::{STANDARD, URL_SAFE_NO_PAD};
use base64::Engine as _;
use ring::signature::{
    RsaPublicKeyComponents, UnparsedPublicKey, ECDSA_P256_SHA256_FIXED, RSA_PKCS1_2048_8192_SHA256,
};
use serde::Deserialize;
use serde_json::Value;

/// Why a person was not signed in.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OidcError {
    /// The provider could not be reached, or answered with something that is
    /// not its configuration, its keys or a token.
    Provider(&'static str),
    /// The provider answered, and what it said does not identify the person
    /// for this login: the text names the check that failed.
    Token(&'static str),
}

impl std::fmt::Display for OidcError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Provider(what) => write!(f, "the identity provider {what}"),
            Self::Token(what) => write!(f, "the ID token {what}"),
        }
    }
}

/// Who the provider says the person is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Identity {
    pub sub: String,
    pub name: String,
}

#[derive(Debug, Clone, Deserialize)]
struct Discovery {
    authorization_endpoint: String,
    token_endpoint: String,
    jwks_uri: String,
}

#[derive(Debug, Clone, Deserialize)]
struct Jwk {
    kty: String,
    kid: Option<String>,
    n: Option<String>,
    e: Option<String>,
    crv: Option<String>,
    x: Option<String>,
    y: Option<String>,
}

#[derive(Deserialize)]
struct Jwks {
    keys: Vec<Jwk>,
}

#[derive(Deserialize)]
struct Tokens {
    id_token: Option<String>,
}

#[derive(Deserialize)]
struct Header {
    alg: String,
    kid: Option<String>,
}

/// The identity provider, as configured by the deployer.
pub struct Provider {
    issuer: String,
    client_id: String,
    client_secret: String,
    redirect_uri: String,
    agent: ureq::Agent,
    discovery: Mutex<Option<Discovery>>,
    keys: Mutex<Option<(Instant, Vec<Jwk>)>>,
}

/// Sixty seconds of leeway on the token's expiry.
const LEEWAY: u64 = 60;
/// Keys are fetched again at most this often, when a token names one that is not known.
const KEYS_AGAIN: Duration = Duration::from_secs(60);

fn url_safe(text: &str) -> Result<Vec<u8>, OidcError> {
    URL_SAFE_NO_PAD
        .decode(text.trim_end_matches('='))
        .map_err(|_| OidcError::Token("is not base64url"))
}

/// The S256 challenge of a verifier.
pub fn challenge(verifier: &str) -> String {
    let digest = ring::digest::digest(&ring::digest::SHA256, verifier.as_bytes());
    URL_SAFE_NO_PAD.encode(digest.as_ref())
}

impl Provider {
    pub fn new(issuer: &str, client_id: &str, client_secret: &str, redirect_uri: &str) -> Self {
        let agent = ureq::Agent::config_builder()
            .timeout_global(Some(Duration::from_secs(10)))
            .max_redirects(0)
            .build()
            .new_agent();
        Provider {
            issuer: issuer.trim_end_matches('/').to_owned(),
            client_id: client_id.to_owned(),
            client_secret: client_secret.to_owned(),
            redirect_uri: redirect_uri.to_owned(),
            agent,
            discovery: Mutex::new(None),
            keys: Mutex::new(None),
        }
    }

    pub fn issuer(&self) -> &str {
        &self.issuer
    }

    fn fetch<T: serde::de::DeserializeOwned>(
        &self,
        url: &str,
        what: &'static str,
    ) -> Result<T, OidcError> {
        let mut response = self
            .agent
            .get(url)
            .call()
            .map_err(|_| OidcError::Provider(what))?;
        let text = response
            .body_mut()
            .read_to_string()
            .map_err(|_| OidcError::Provider(what))?;
        serde_json::from_str(&text).map_err(|_| OidcError::Provider(what))
    }

    /// The provider's endpoints, fetched once from the issuer and kept.
    fn discovered(&self) -> Result<Discovery, OidcError> {
        if let Some(discovery) = self
            .discovery
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .clone()
        {
            return Ok(discovery);
        }
        let discovery: Discovery = self.fetch(
            &format!("{}/.well-known/openid-configuration", self.issuer),
            "did not give its configuration",
        )?;
        *self.discovery.lock().unwrap_or_else(|p| p.into_inner()) = Some(discovery.clone());
        Ok(discovery)
    }

    /// The provider's keys, fetched when needed and when a token names one
    /// that is not known, at most once a minute.
    fn keys(&self, again: bool) -> Result<Vec<Jwk>, OidcError> {
        let kept = self.keys.lock().unwrap_or_else(|p| p.into_inner()).clone();
        match kept {
            Some((fetched, keys)) if !again || fetched.elapsed() < KEYS_AGAIN => return Ok(keys),
            _ => {}
        }
        let discovery = self.discovered()?;
        let jwks: Jwks = self.fetch(&discovery.jwks_uri, "did not give its keys")?;
        *self.keys.lock().unwrap_or_else(|p| p.into_inner()) =
            Some((Instant::now(), jwks.keys.clone()));
        Ok(jwks.keys)
    }

    /// Where the browser is sent to sign in.
    pub fn authorization_url(
        &self,
        state: &str,
        nonce: &str,
        verifier: &str,
    ) -> Result<String, OidcError> {
        let discovery = self.discovered()?;
        let query = form_urlencoded::Serializer::new(String::new())
            .append_pair("response_type", "code")
            .append_pair("scope", "openid profile")
            .append_pair("client_id", &self.client_id)
            .append_pair("redirect_uri", &self.redirect_uri)
            .append_pair("state", state)
            .append_pair("nonce", nonce)
            .append_pair("code_challenge", &challenge(verifier))
            .append_pair("code_challenge_method", "S256")
            .finish();
        let joiner = if discovery.authorization_endpoint.contains('?') {
            '&'
        } else {
            '?'
        };
        Ok(format!(
            "{}{joiner}{query}",
            discovery.authorization_endpoint
        ))
    }

    /// The code exchanged at the provider and the ID token verified: who the
    /// person is, for a login with `nonce`.
    pub fn exchange(&self, code: &str, verifier: &str, nonce: &str) -> Result<Identity, OidcError> {
        let discovery = self.discovered()?;
        // The client's credentials as HTTP basic, each form-encoded first (RFC 6749, 2.3.1).
        let encode =
            |text: &str| form_urlencoded::byte_serialize(text.as_bytes()).collect::<String>();
        let basic = STANDARD.encode(format!(
            "{}:{}",
            encode(&self.client_id),
            encode(&self.client_secret)
        ));
        let mut response = self
            .agent
            .post(&discovery.token_endpoint)
            .header("authorization", &format!("Basic {basic}"))
            .header("accept", "application/json")
            .send_form([
                ("grant_type", "authorization_code"),
                ("code", code),
                ("redirect_uri", self.redirect_uri.as_str()),
                ("code_verifier", verifier),
            ])
            .map_err(|_| OidcError::Provider("did not exchange the code"))?;
        let text = response
            .body_mut()
            .read_to_string()
            .map_err(|_| OidcError::Provider("did not exchange the code"))?;
        let tokens: Tokens = serde_json::from_str(&text)
            .map_err(|_| OidcError::Provider("did not exchange the code"))?;
        let id_token = tokens
            .id_token
            .ok_or(OidcError::Provider("gave no ID token"))?;
        self.verify(&id_token, nonce)
    }

    /// The ID token checked: its signature against the provider's keys, and
    /// its issuer, audience, expiry and nonce.
    fn verify(&self, token: &str, nonce: &str) -> Result<Identity, OidcError> {
        let mut parts = token.split('.');
        let (Some(header), Some(payload), Some(signature), None) =
            (parts.next(), parts.next(), parts.next(), parts.next())
        else {
            return Err(OidcError::Token("is not three parts"));
        };
        let head: Header = serde_json::from_slice(&url_safe(header)?)
            .map_err(|_| OidcError::Token("has no readable header"))?;
        let signature = url_safe(signature)?;
        let signed = format!("{header}.{payload}");
        let key = match self.key_for(head.kid.as_deref(), false)? {
            Some(key) => key,
            None => self
                .key_for(head.kid.as_deref(), true)?
                .ok_or(OidcError::Token(
                    "is signed by a key the provider does not publish",
                ))?,
        };
        verify_signature(&head.alg, &key, signed.as_bytes(), &signature)?;

        let claims: Value = serde_json::from_slice(&url_safe(payload)?)
            .map_err(|_| OidcError::Token("has no readable claims"))?;
        let text = |name: &str| claims.get(name).and_then(Value::as_str);
        if text("iss").map(|iss| iss.trim_end_matches('/')) != Some(self.issuer.as_str()) {
            return Err(OidcError::Token("is not from the issuer"));
        }
        let for_this_client = match claims.get("aud") {
            Some(Value::String(aud)) => aud == &self.client_id,
            Some(Value::Array(auds)) => auds.iter().any(|aud| aud == self.client_id.as_str()),
            _ => false,
        };
        if !for_this_client {
            return Err(OidcError::Token("is not for this client"));
        }
        let exp = claims
            .get("exp")
            .and_then(Value::as_u64)
            .ok_or(OidcError::Token("has no expiry"))?;
        if exp + LEEWAY <= crate::session::now() {
            return Err(OidcError::Token("has expired"));
        }
        if text("nonce") != Some(nonce) {
            return Err(OidcError::Token("is not for this login"));
        }
        let sub = text("sub")
            .filter(|sub| !sub.is_empty())
            .ok_or(OidcError::Token("names no subject"))?;
        let name = text("name")
            .or_else(|| text("preferred_username"))
            .or_else(|| text("email"))
            .unwrap_or(sub);
        Ok(Identity {
            sub: sub.to_owned(),
            name: name.to_owned(),
        })
    }

    /// The published key `kid` names; without a kid, the one key there is.
    fn key_for(&self, kid: Option<&str>, again: bool) -> Result<Option<Jwk>, OidcError> {
        let keys = self.keys(again)?;
        Ok(match kid {
            Some(kid) => keys.into_iter().find(|key| key.kid.as_deref() == Some(kid)),
            None if keys.len() == 1 => keys.into_iter().next(),
            None => None,
        })
    }
}

fn verify_signature(
    alg: &str,
    key: &Jwk,
    signed: &[u8],
    signature: &[u8],
) -> Result<(), OidcError> {
    let field = |value: &Option<String>| -> Result<Vec<u8>, OidcError> {
        url_safe(
            value
                .as_deref()
                .ok_or(OidcError::Token("names a key that is not complete"))?,
        )
    };
    let verified = match (alg, key.kty.as_str()) {
        ("RS256", "RSA") => RsaPublicKeyComponents {
            n: field(&key.n)?,
            e: field(&key.e)?,
        }
        .verify(&RSA_PKCS1_2048_8192_SHA256, signed, signature)
        .is_ok(),
        ("ES256", "EC") if key.crv.as_deref() == Some("P-256") => {
            let mut point = vec![0x04];
            point.extend(field(&key.x)?);
            point.extend(field(&key.y)?);
            UnparsedPublicKey::new(&ECDSA_P256_SHA256_FIXED, point)
                .verify(signed, signature)
                .is_ok()
        }
        _ => {
            return Err(OidcError::Token(
                "is signed in a way the gateway does not verify",
            ))
        }
    };
    if verified {
        Ok(())
    } else {
        Err(OidcError::Token("is not signed by the provider's key"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_challenge_is_the_s256_of_the_verifier() {
        // RFC 7636, appendix B.
        assert_eq!(
            challenge("dBjftJeZ4CVP-mB92K27uhbUJU1p1r_wW1gFWFOEjXk"),
            "E9Melhoa2OwvFrEMTJguCHaoeK1t8URWbuGJSstw-cM"
        );
    }

    #[test]
    fn a_token_in_the_wrong_shape_is_refused_before_any_key_is_asked_for() {
        let provider = Provider::new(
            "https://issuer.example/",
            "client",
            "secret",
            "https://app/cb",
        );
        assert_eq!(provider.issuer(), "https://issuer.example");
        assert_eq!(
            provider.verify("a.b", "n"),
            Err(OidcError::Token("is not three parts"))
        );
        assert_eq!(
            provider.verify("!.!.!", "n"),
            Err(OidcError::Token("is not base64url"))
        );
    }
}
