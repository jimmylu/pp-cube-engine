//! The two services the gateway calls, as gRPC clients.
//!
//! The contracts are copies of the services' proto files, from which only
//! clients are generated: the gateway serves nothing over gRPC and embeds
//! neither service. Each client holds one lazy channel, over TLS where the
//! address is `https`, and sends the service's read token with every request.

use std::future::Future;
use std::time::Duration;

use tonic::metadata::{Ascii, MetadataValue};
use tonic::transport::{Certificate, Channel, ClientTlsConfig, Endpoint};
use tonic::{Code, Request, Response, Status};

pub mod metric {
    tonic::include_proto!("ppcube.metric.v1");
}
pub mod catalogue {
    tonic::include_proto!("ppcube.catalogue.v1");
}

pub use catalogue::catalogue_service_client::CatalogueServiceClient;
pub use metric::metric_service_client::MetricServiceClient;

/// Why a call gave no result of the service's.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Transport {
    /// The service cannot be reached.
    Unreachable,
    /// The service did not answer in time.
    Late,
    /// The service says the request is not one: the message is the service's
    /// fixed text about the request's shape.
    Invalid(String),
    /// Any other gRPC status, by code.
    Status(Code),
}

/// One service: where it is, and the token it is called with.
#[derive(Clone)]
pub struct Service {
    channel: Channel,
    token: MetadataValue<Ascii>,
}

/// The scheme and host of a service's address, if it is one.
pub fn address_parts(address: &str) -> Option<(&str, &str)> {
    let (scheme, rest) = address.split_once("://")?;
    if !matches!(scheme, "http" | "https") {
        return None;
    }
    let authority = rest.split('/').next()?;
    let host = authority
        .rsplit_once(':')
        .map_or(authority, |(host, _)| host)
        .trim_matches(|c| c == '[' || c == ']');
    (!host.is_empty()).then_some((scheme, host))
}

impl Service {
    /// A client of the service at `address`. An `https` address needs `ca`,
    /// the PEM of the authority that signed the service's certificate; a
    /// token is the trimmed content of a file.
    pub fn new(address: &str, ca: Option<&[u8]>, token: &str) -> Result<Self, String> {
        let (scheme, _) = address_parts(address).ok_or_else(|| {
            "a service's address is http://host:port or https://host:port".to_owned()
        })?;
        let mut endpoint = Endpoint::from_shared(address.to_owned())
            .map_err(|_| "a service's address is not a URI".to_owned())?
            .connect_timeout(Duration::from_secs(5));
        if scheme == "https" {
            let ca = ca.ok_or_else(|| {
                "a service over https needs --service-ca, the authority that signed its certificate"
                    .to_owned()
            })?;
            endpoint = endpoint
                .tls_config(ClientTlsConfig::new().ca_certificate(Certificate::from_pem(ca)))
                .map_err(|error| format!("the service's TLS could not be set up: {error}"))?;
        }
        let token = MetadataValue::try_from(format!("Bearer {token}"))
            .map_err(|_| "a token is visible ASCII".to_owned())?;
        Ok(Service {
            channel: endpoint.connect_lazy(),
            token,
        })
    }

    pub fn metric(&self) -> MetricServiceClient<Channel> {
        MetricServiceClient::new(self.channel.clone())
    }

    pub fn catalogue(&self) -> CatalogueServiceClient<Channel> {
        CatalogueServiceClient::new(self.channel.clone())
    }

    /// `message` as a request with the token and the deadline the service is
    /// told about.
    pub fn request<T>(&self, message: T, deadline: Duration) -> Request<T> {
        let mut request = Request::new(message);
        request
            .metadata_mut()
            .insert("authorization", self.token.clone());
        request.set_timeout(deadline);
        request
    }
}

/// The result of `call`, within `deadline`, or why there is none.
pub async fn within<T>(
    deadline: Duration,
    call: impl Future<Output = Result<Response<T>, Status>>,
) -> Result<T, Transport> {
    match tokio::time::timeout(deadline, call).await {
        Ok(Ok(response)) => Ok(response.into_inner()),
        Ok(Err(status)) => Err(match status.code() {
            Code::Unavailable => Transport::Unreachable,
            // `Cancelled` is what tonic says when the deadline the request
            // carried expires on the client's side.
            Code::DeadlineExceeded | Code::Cancelled => Transport::Late,
            Code::InvalidArgument => Transport::Invalid(status.message().to_owned()),
            code => Transport::Status(code),
        }),
        Err(_) => Err(Transport::Late),
    }
}

/// The two services and how long each call may take.
pub struct Upstreams {
    pub metric: Service,
    pub catalogue: Service,
    /// For every call but `Compute`.
    pub call: Duration,
    /// For `Compute`: longer than the metric service waits for an engine.
    pub compute: Duration,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn addresses_are_read() {
        assert_eq!(
            address_parts("https://pp-cube-engine-metric:50061"),
            Some(("https", "pp-cube-engine-metric"))
        );
        assert_eq!(
            address_parts("http://127.0.0.1:50071/"),
            Some(("http", "127.0.0.1"))
        );
        assert_eq!(address_parts("http://[::1]:5"), Some(("http", "::1")));
        assert_eq!(address_parts("ftp://x"), None);
        assert_eq!(address_parts("localhost:1"), None);
        assert!(Service::new("https://host:1", None, "a-token-of-sixteen-or-more").is_err());
        assert!(Service::new("http://host:1", None, "a-token-of-sixteen-or-more").is_ok());
    }
}
