use http::Uri;
use http::uri::{Authority, Scheme};

const HOSTS_OF_THIS_COMPUTER: [&str; 3] = ["localhost", "127.0.0.1", "[::1]"];

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Address(String);

#[must_use]
pub fn is_a_host_and_a_port(authority: &Authority) -> bool {
    let host = authority.host();
    let port = authority
        .port_u16()
        .map_or_else(String::new, |port| format!(":{port}"));
    !host.is_empty() && authority.as_str() == format!("{host}{port}")
}

fn keeps_the_key_private(scheme: &Scheme, host: &str) -> bool {
    *scheme == Scheme::HTTPS || (*scheme == Scheme::HTTP && HOSTS_OF_THIS_COMPUTER.contains(&host))
}

fn can_be_used(address: &Uri) -> bool {
    let (Some(scheme), Some(authority)) = (address.scheme(), address.authority()) else {
        return false;
    };
    address.query().is_none()
        && is_a_host_and_a_port(authority)
        && keeps_the_key_private(scheme, authority.host())
}

impl Address {
    #[must_use]
    pub fn of(text: &str) -> Option<Self> {
        let address = text.parse().ok()?;
        (!text.contains('#') && can_be_used(&address)).then(|| Self(text.to_owned()))
    }

    #[must_use]
    pub fn text(&self) -> &str {
        &self.0
    }

    #[must_use]
    pub fn followed_by(&self, path: &str) -> String {
        format!("{}{path}", self.0.strip_suffix('/').unwrap_or(&self.0))
    }
}
