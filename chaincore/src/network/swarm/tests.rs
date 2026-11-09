use std::{net::TcpListener, time::Duration};

use libp2p::{futures::StreamExt, swarm::SwarmEvent, Multiaddr};
use tokio::time::timeout;

use super::create_swarm;

fn free_address() -> Multiaddr {
    let port = TcpListener::bind("127.0.0.1:0")
        .unwrap()
        .local_addr()
        .unwrap()
        .port();

    format!("/ip4/127.0.0.1/tcp/{}", port).parse().unwrap()
}

#[tokio::test]
async fn two_swarms_establish_a_connection() {
    let address = free_address();

    let mut listener = create_swarm().unwrap();
    let mut dialer = create_swarm().unwrap();

    listener.listen_on(address.clone()).unwrap();
    dialer.dial(address).unwrap();

    let connected = timeout(Duration::from_secs(10), async {
        let mut established = 0;

        while established < 2 {
            let event = tokio::select! {
                event = listener.select_next_some() => event,
                event = dialer.select_next_some() => event,
            };

            if matches!(event, SwarmEvent::ConnectionEstablished { .. }) {
                established += 1;
            }
        }
    })
    .await;

    assert!(connected.is_ok());
}
