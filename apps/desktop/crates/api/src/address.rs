use std::{fmt, net::IpAddr, net::Ipv6Addr};
use thiserror::Error;
use url::{Host, Url};

/// Where a server is, checked so that a password never crosses the internet unencrypted.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ServerAddress {
    origin: Url,
}

#[derive(Clone, Copy, Debug, Error, PartialEq, Eq)]
pub enum AddressProblem {
    #[error("Enter the address of your server, for example 192.168.1.20:4810.")]
    Unreadable,
    #[error("Outside your home network the address has to start with https.")]
    NotEncrypted,
}

impl ServerAddress {
    /// Reads an address as people type it. Without a scheme it is `http` for a server at home
    /// and `https` for any other.
    pub fn parse(typed: &str) -> Result<Self, AddressProblem> {
        let typed = typed.trim();
        let url = if typed.contains("://") {
            Url::parse(typed)
        } else {
            Url::parse(&format!("http://{typed}")).and_then(|url| {
                let scheme = if is_at_home(&url) { "http" } else { "https" };
                Url::parse(&format!("{scheme}://{typed}"))
            })
        }
        .map_err(|_| AddressProblem::Unreadable)?;

        if !matches!(url.scheme(), "http" | "https") || !has_real_host(&url) {
            return Err(AddressProblem::Unreadable);
        }
        if url.scheme() == "http" && !is_at_home(&url) {
            return Err(AddressProblem::NotEncrypted);
        }
        // Whatever follows the host (a console page someone copied) and any name or password in
        // the address are left out.
        let origin = Url::parse(&url.origin().ascii_serialization())
            .map_err(|_| AddressProblem::Unreadable)?;
        Ok(Self { origin })
    }

    pub fn is_encrypted(&self) -> bool {
        self.origin.scheme() == "https"
    }

    /// The full address of a path on this server.
    pub(crate) fn join(&self, path: &str) -> String {
        format!("{}{path}", self.origin.as_str().trim_end_matches('/'))
    }
}

impl fmt::Display for ServerAddress {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.origin.as_str().trim_end_matches('/'))
    }
}

/// URLs allow signs in a name that no server has, mostly from typing `;` for `:`.
fn has_real_host(url: &Url) -> bool {
    match url.host() {
        Some(Host::Domain(name)) => name
            .chars()
            .all(|letter| letter.is_ascii_alphanumeric() || "-._".contains(letter)),
        Some(_) => true,
        None => false,
    }
}

/// Whether the address can only be inside the home network, or a private network over it.
fn is_at_home(url: &Url) -> bool {
    match url.host() {
        Some(Host::Ipv4(ip)) => is_private(IpAddr::V4(ip)),
        Some(Host::Ipv6(ip)) => is_private(IpAddr::V6(ip)),
        Some(Host::Domain(name)) => {
            let name = name.trim_end_matches('.').to_ascii_lowercase();
            const HOME_ENDINGS: [&str; 7] = [
                ".local",
                ".lan",
                ".home",
                ".internal",
                ".localhost",
                ".home.arpa",
                ".ts.net",
            ];
            !name.contains('.') || HOME_ENDINGS.iter().any(|ending| name.ends_with(ending))
        }
        None => false,
    }
}

fn is_private(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(ip) => {
            let [first, second, ..] = ip.octets();
            // 100.64.0.0/10 is what private networks such as Tailscale hand out.
            let is_shared_range = first == 100 && (64..128).contains(&second);
            ip.is_private() || ip.is_loopback() || ip.is_link_local() || is_shared_range
        }
        IpAddr::V6(ip) => {
            if let Some(ip) = ip.to_ipv4_mapped() {
                return is_private(IpAddr::V4(ip));
            }
            ip == Ipv6Addr::LOCALHOST || ip.is_unique_local() || ip.is_unicast_link_local()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(typed: &str) -> Result<String, AddressProblem> {
        ServerAddress::parse(typed).map(|address| address.to_string())
    }

    #[test]
    fn fills_in_the_scheme() {
        assert_eq!(
            read(" 192.168.1.20:4810 "),
            Ok("http://192.168.1.20:4810".into())
        );
        assert_eq!(read("attic:4810"), Ok("http://attic:4810".into()));
        assert_eq!(read("attic.local"), Ok("http://attic.local".into()));
        assert_eq!(read("localhost:4810"), Ok("http://localhost:4810".into()));
        assert_eq!(
            read("media.example.com"),
            Ok("https://media.example.com".into())
        );
        assert_eq!(read("[fd00::1]:4810"), Ok("http://[fd00::1]:4810".into()));
    }

    #[test]
    fn keeps_only_the_origin() {
        assert_eq!(
            read("https://me:secret@media.example.com/library?x=1#top"),
            Ok("https://media.example.com".into())
        );
    }

    #[test]
    fn refuses_an_unencrypted_address_on_the_internet() {
        for typed in [
            "http://media.example.com",
            "http://8.8.8.8",
            "http://100.128.0.1",
        ] {
            assert_eq!(read(typed), Err(AddressProblem::NotEncrypted), "{typed}");
        }
        assert_eq!(
            read("http://100.96.0.1:4810"),
            Ok("http://100.96.0.1:4810".into())
        );
    }

    #[test]
    fn refuses_what_is_no_address() {
        for typed in [
            "",
            "   ",
            "ftp://attic",
            "file:///c:/x",
            "http://",
            "a b",
            "10.0.0.1;4810",
        ] {
            assert_eq!(read(typed), Err(AddressProblem::Unreadable), "{typed}");
        }
    }
}
