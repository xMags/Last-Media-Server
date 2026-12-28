use std::{
    net::{Ipv4Addr, SocketAddr, TcpStream},
    time::Duration,
};

/// The port the server has everywhere, also in Docker.
pub const USUAL_PORT: u16 = 4810;
/// Where the ports of profiles start, so that a trial never takes the usual one.
pub const PROFILE_PORT: u16 = 4860;
const PORTS_TRIED: u16 = 20;
const ANSWER_TIME: Duration = Duration::from_millis(250);

/// The first port from `start` on that nothing on this PC answers at.
///
/// Asking beats trying to listen: Windows lets a program listen beside one that already does,
/// and may ask the person about its firewall for it.
pub fn free_port(start: u16) -> Option<u16> {
    (start..start + PORTS_TRIED).find(|port| !is_taken(*port))
}

pub fn is_taken(port: u16) -> bool {
    let address = SocketAddr::from((Ipv4Addr::LOCALHOST, port));
    TcpStream::connect_timeout(&address, ANSWER_TIME).is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::net::TcpListener;

    #[test]
    fn passes_over_a_port_in_use() {
        let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
        let port = listener.local_addr().unwrap().port();
        assert!(is_taken(port));
        assert_ne!(free_port(port), Some(port));
    }
}
