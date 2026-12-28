use std::net::{IpAddr, Ipv4Addr, UdpSocket};

/// Any address beyond the home works. Nothing is ever sent there.
const SOMEWHERE_OUTSIDE: (Ipv4Addr, u16) = (Ipv4Addr::new(192, 0, 2, 1), 9);

/// The address of this PC in the home network, or nothing without a network.
pub fn home_ip() -> Option<IpAddr> {
    let socket = UdpSocket::bind((Ipv4Addr::UNSPECIFIED, 0)).ok()?;
    // For UDP this only makes Windows pick the network it would use.
    socket.connect(SOMEWHERE_OUTSIDE).ok()?;
    let ip = socket.local_addr().ok()?.ip();
    (!ip.is_loopback() && !ip.is_unspecified()).then_some(ip)
}
