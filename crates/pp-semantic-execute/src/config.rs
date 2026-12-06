//! Connections to engines, by the name of a data source.
//!
//! A connection file says where an engine is and who asks. It never holds a
//! secret: it names the environment variable or the file that does, so the
//! file can be kept with other configuration.

use std::collections::BTreeMap;
use std::fmt;
use std::time::Duration;

use pp_cube_compile::DialectId;
use serde::Deserialize;

/// The engines a connection can name.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Engine {
    Presto,
    Druid,
    /// Asked over MySQL's protocol, on the query port of a frontend.
    Doris,
}

/// Why a connection file, or a connection, is not usable. The message names
/// the data source and the key, and never a secret.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConfigError(pub String);

impl fmt::Display for ConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for ConfigError {}

/// One engine, and the account that asks it.
#[derive(Clone, PartialEq, Eq)]
pub struct Connection {
    engine: Engine,
    origin: String,
    user: String,
    secret: Option<String>,
    catalog: Option<String>,
    schema: Option<String>,
    ca_file: Option<String>,
    timeout: Duration,
}

impl fmt::Debug for Connection {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Connection")
            .field("engine", &self.engine)
            .field("origin", &self.origin)
            .field("user", &self.user)
            .field("secret", &self.secret.as_ref().map(|_| "set"))
            .field("catalog", &self.catalog)
            .field("schema", &self.schema)
            .field("ca_file", &self.ca_file)
            .field("timeout", &self.timeout)
            .finish()
    }
}

/// The time a statement may take when the file says nothing.
const DEFAULT_TIMEOUT: Duration = Duration::from_secs(60);

/// Whether an origin is on this host: by its parsed host, never by how its
/// text begins, since `127.example.com` is somebody else's.
fn loopback(origin: &str) -> bool {
    let Ok(uri) = origin.parse::<ureq::http::Uri>() else {
        return false;
    };
    match uri.host() {
        Some("localhost" | "[::1]" | "::1") => true,
        Some(host) => host
            .parse::<std::net::Ipv4Addr>()
            .is_ok_and(|address| address.is_loopback()),
        None => false,
    }
}

impl Connection {
    /// A connection to the engine at `url`: a scheme, a host and perhaps a
    /// port, and nothing else. Presto and Druid are asked over `http` or
    /// `https`; Doris over MySQL's protocol, written `mysql` or, encrypted,
    /// `mysqls`.
    pub fn new(engine: Engine, url: &str, user: &str) -> Result<Self, ConfigError> {
        let bad = |what: &str| ConfigError(format!("the URL {what}"));
        let uri: ureq::http::Uri = url.parse().map_err(|_| bad("is not a URL"))?;
        let scheme = uri.scheme_str().ok_or_else(|| bad("has no scheme"))?;
        let schemes = match engine {
            Engine::Presto | Engine::Druid => ["http", "https"],
            Engine::Doris => ["mysql", "mysqls"],
        };
        if !schemes.contains(&scheme) {
            return Err(bad(&format!("is not {} or {}", schemes[0], schemes[1])));
        }
        let authority = uri.authority().ok_or_else(|| bad("has no host"))?.as_str();
        if authority.contains('@') {
            return Err(bad("carries a user; the account is stated apart from it"));
        }
        if !matches!(uri.path(), "" | "/") || uri.query().is_some() {
            return Err(bad(
                "has a path or a query; an engine is named by its origin",
            ));
        }
        if user.is_empty() || user.contains(':') || user.chars().any(char::is_control) {
            return Err(ConfigError(
                "the user is empty, or has a `:` or a control character".to_owned(),
            ));
        }
        Ok(Connection {
            engine,
            origin: format!("{scheme}://{authority}"),
            user: user.to_owned(),
            secret: None,
            catalog: None,
            schema: None,
            ca_file: None,
            timeout: DEFAULT_TIMEOUT,
        })
    }

    /// With the account's secret. It is sent to the engine with every
    /// request, so the connection has to be encrypted, or stay on this host.
    pub fn with_secret(mut self, secret: &str) -> Result<Self, ConfigError> {
        let plain = self.origin.starts_with("http://") || self.origin.starts_with("mysql://");
        if plain && !loopback(&self.origin) {
            return Err(ConfigError(
                "a secret is sent only over an encrypted connection (https, mysqls), or to this host"
                    .to_owned(),
            ));
        }
        if secret.is_empty() {
            return Err(ConfigError("the secret is empty".to_owned()));
        }
        self.secret = Some(secret.to_owned());
        Ok(self)
    }

    pub fn with_catalog(mut self, catalog: &str) -> Self {
        self.catalog = Some(catalog.to_owned());
        self
    }

    pub fn with_schema(mut self, schema: &str) -> Self {
        self.schema = Some(schema.to_owned());
        self
    }

    /// With the certificates a `mysqls` connection trusts, in a PEM file,
    /// in place of the public ones: for an engine whose certificate an
    /// authority of one's own signed.
    pub fn with_ca_file(mut self, path: &str) -> Result<Self, ConfigError> {
        if !self.origin.starts_with("mysqls://") {
            return Err(ConfigError(
                "`ca_file` is for a `mysqls` connection".to_owned(),
            ));
        }
        self.ca_file = Some(path.to_owned());
        Ok(self)
    }

    pub fn with_timeout(mut self, timeout: Duration) -> Self {
        self.timeout = timeout;
        self
    }

    pub fn engine(&self) -> Engine {
        self.engine
    }

    /// The dialect a statement for this engine is compiled in.
    pub fn dialect(&self) -> DialectId {
        match self.engine {
            Engine::Presto => DialectId::Presto,
            Engine::Druid => DialectId::Druid,
            Engine::Doris => DialectId::Doris,
        }
    }

    /// Scheme, host and port, without a trailing `/`.
    pub fn origin(&self) -> &str {
        &self.origin
    }

    pub fn user(&self) -> &str {
        &self.user
    }

    pub fn catalog(&self) -> Option<&str> {
        self.catalog.as_deref()
    }

    pub fn schema(&self) -> Option<&str> {
        self.schema.as_deref()
    }

    pub fn ca_file(&self) -> Option<&str> {
        self.ca_file.as_deref()
    }

    pub fn timeout(&self) -> Duration {
        self.timeout
    }

    pub(crate) fn secret(&self) -> Option<&str> {
        self.secret.as_deref()
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct File {
    data_sources: BTreeMap<String, Source>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Source {
    engine: String,
    url: String,
    user: String,
    /// Read so that it can be refused with a reason; a secret is not written here.
    #[serde(default, rename = "password")]
    inline: Option<serde_norway::Value>,
    #[serde(rename = "password_env")]
    secret_env: Option<String>,
    #[serde(rename = "password_file")]
    secret_file: Option<String>,
    catalog: Option<String>,
    schema: Option<String>,
    ca_file: Option<String>,
    timeout_seconds: Option<u64>,
}

/// The key of a secret written into the file itself, which is refused.
const INLINE: &str = "password";

/// The connections of a file, by data source.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Connections {
    by_source: BTreeMap<String, Connection>,
}

impl Connections {
    /// Reads a connection file. `env` gives the value of an environment
    /// variable and `file` the text of a file; a secret comes from one of
    /// them and from nowhere else.
    pub fn parse(
        text: &str,
        env: &dyn Fn(&str) -> Option<String>,
        file: &dyn Fn(&str) -> std::io::Result<String>,
    ) -> Result<Self, ConfigError> {
        let parsed: File = serde_norway::from_str(text).map_err(|error| {
            ConfigError(format!("the connection file is not understood: {error}"))
        })?;
        let mut by_source = BTreeMap::new();
        for (name, source) in parsed.data_sources {
            let at = |message: String| ConfigError(format!("data source `{name}`: {message}"));
            let engine = match source.engine.as_str() {
                "presto" => Engine::Presto,
                "druid" => Engine::Druid,
                "doris" => Engine::Doris,
                other => {
                    return Err(at(format!(
                        "`{other}` is not an engine: presto, druid, doris"
                    )))
                }
            };
            if source.inline.is_some() {
                return Err(at(format!(
                    "a secret is not written in this file; `{INLINE}_env` names the environment variable that holds it, `{INLINE}_file` the file"
                )));
            }
            let mut connection =
                Connection::new(engine, &source.url, &source.user).map_err(|error| at(error.0))?;
            let secret = match (&source.secret_env, &source.secret_file) {
                (Some(_), Some(_)) => {
                    return Err(at(format!(
                        "`{INLINE}_env` and `{INLINE}_file` are both given; one holds the secret"
                    )))
                }
                (Some(variable), None) => Some(env(variable).ok_or_else(|| {
                    at(format!("the environment variable `{variable}` is not set"))
                })?),
                (None, Some(path)) => Some(
                    file(path)
                        .map_err(|error| {
                            at(format!(
                                "the file `{path}` could not be read: {}",
                                error.kind()
                            ))
                        })?
                        .trim_end_matches(['\n', '\r'])
                        .to_owned(),
                ),
                (None, None) => None,
            };
            if let Some(secret) = secret {
                connection = connection
                    .with_secret(&secret)
                    .map_err(|error| at(error.0))?;
            }
            if let Some(catalog) = &source.catalog {
                connection = connection.with_catalog(catalog);
            }
            if let Some(schema) = &source.schema {
                connection = connection.with_schema(schema);
            }
            if let Some(path) = &source.ca_file {
                connection = connection.with_ca_file(path).map_err(|error| at(error.0))?;
            }
            match source.timeout_seconds {
                Some(0) => return Err(at("`timeout_seconds` is zero".to_owned())),
                Some(seconds) => {
                    connection = connection.with_timeout(Duration::from_secs(seconds));
                }
                None => {}
            }
            by_source.insert(name, connection);
        }
        Ok(Connections { by_source })
    }

    /// Reads the connection file at `path`, with the environment and the
    /// files of this process.
    pub fn load(path: &std::path::Path) -> Result<Self, ConfigError> {
        let text = std::fs::read_to_string(path).map_err(|error| {
            ConfigError(format!(
                "the connection file `{}` could not be read: {}",
                path.display(),
                error.kind()
            ))
        })?;
        Self::parse(&text, &|name| std::env::var(name).ok(), &|path| {
            std::fs::read_to_string(path)
        })
    }

    /// The connection of a data source.
    pub fn get(&self, data_source: &str) -> Option<&Connection> {
        self.by_source.get(data_source)
    }

    /// The names of the data sources, in order.
    pub fn data_sources(&self) -> impl Iterator<Item = &str> {
        self.by_source.keys().map(String::as_str)
    }
}
