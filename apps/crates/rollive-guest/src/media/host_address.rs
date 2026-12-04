use std::net::{IpAddr, Ipv4Addr, UdpSocket};

/// Any routable address works: connecting a UDP socket sends nothing, it only picks a route.
const PROBE: &str = "192.0.2.1:9";

/// The LAN address browsers can reach; loopback when the machine has no route.
pub fn host_address() -> IpAddr {
    UdpSocket::bind("0.0.0.0:0")
        .and_then(|socket| socket.connect(PROBE).map(|()| socket))
        .and_then(|socket| socket.local_addr())
        .map_or(IpAddr::V4(Ipv4Addr::LOCALHOST), |addr| addr.ip())
}
