//! Finds Tapo devices on the local network, without a login.
//!
//! The `tapo` crate can do this too, but it broadcasts a single query every
//! three seconds. Wi-Fi does not resend a lost broadcast, so on a weak link it
//! missed a bulb about half of the time. This search repeats its broadcasts
//! and also asks every address directly, which Wi-Fi does resend.

use std::collections::BTreeSet;
use std::net::Ipv4Addr;
use std::time::Duration;

use serde::Serialize;
use serde_json::{Value, json};
use tokio::net::UdpSocket;
use tokio::time::{Instant, sleep, timeout_at};

use crate::device::Kind;

const PORT: u16 = 20002;
const HEADER: usize = 16;
const ROUNDS: u32 = 10;
const ROUND: Duration = Duration::from_millis(400);
/// The rounds that ask every address. The first ones only broadcast, since
/// this many messages at once slow down the answers.
const SWEEPS: [u32; 2] = [2, 6];

/// Devices only answer a query that carries a public key. They use it to
/// encrypt a part of the answer that is not needed here, so the private key
/// was thrown away.
const PUBLIC_KEY: &str = include_str!("discovery_key.pem");

/// A device that answered.
#[derive(Clone, Debug, Serialize)]
pub struct Found {
    pub ip: String,
    pub mac: String,
    pub model: String,
    pub kind: Kind,
}

/// Hands every device to `on_found` once, as soon as it answers. The search
/// ends after a few seconds, or when `on_found` returns `false`.
pub async fn search(mut on_found: impl FnMut(Found) -> bool) {
    let Ok(socket) = UdpSocket::bind("0.0.0.0:0").await else {
        return;
    };
    let _ = socket.set_broadcast(true);
    let (broadcasts, hosts) = targets();
    let query = query();
    let mut seen = BTreeSet::new();

    for round in 0..ROUNDS {
        for target in &broadcasts {
            let _ = socket.send_to(&query, (*target, PORT)).await;
        }
        if SWEEPS.contains(&round) {
            for (index, target) in hosts.iter().enumerate() {
                let _ = socket.send_to(&query, (*target, PORT)).await;
                if index % 32 == 31 {
                    sleep(Duration::from_millis(5)).await;
                }
            }
        }

        let end = Instant::now() + ROUND;
        let mut buffer = [0; 2048];
        // An address without a device is reported as an error on the next
        // receive, which says nothing about the others.
        while let Ok(received) = timeout_at(end, socket.recv_from(&mut buffer)).await {
            if let Ok((size, from)) = received
                && let Some(found) = parse(&buffer[..size], from.ip().to_string())
                && seen.insert(found.mac.clone())
                && !on_found(found)
            {
                return;
            }
        }
    }
}

/// The broadcast addresses, and the neighbours to ask one by one.
fn targets() -> (BTreeSet<Ipv4Addr>, BTreeSet<Ipv4Addr>) {
    let mut broadcasts = BTreeSet::from([Ipv4Addr::BROADCAST]);
    let mut hosts = BTreeSet::new();
    for interface in if_addrs::get_if_addrs().unwrap_or_default() {
        let if_addrs::IfAddr::V4(address) = interface.addr else {
            continue;
        };
        // Only home networks: an adapter without one has a link-local address.
        if !address.ip.is_private() {
            continue;
        }
        broadcasts.extend(address.broadcast);
        let [a, b, c, own] = address.ip.octets();
        hosts.extend(
            (1..255)
                .filter(|host| *host != own)
                .map(|host| Ipv4Addr::new(a, b, c, host)),
        );
    }
    (broadcasts, hosts)
}

fn query() -> Vec<u8> {
    let body = json!({ "params": { "rsa_key": PUBLIC_KEY } }).to_string();
    let mut query = vec![2, 0, 0, 1];
    query.extend((body.len() as u16).to_be_bytes());
    query.extend([17, 0]);
    // A serial number, then the fixed value that the checksum starts from.
    query.extend(std::process::id().to_be_bytes());
    query.extend(0x5A6B_7C8D_u32.to_be_bytes());
    query.extend(body.as_bytes());
    let checksum = crc32fast::hash(&query);
    query[12..HEADER].copy_from_slice(&checksum.to_be_bytes());
    query
}

fn parse(answer: &[u8], ip: String) -> Option<Found> {
    let answer: Value = serde_json::from_slice(answer.get(HEADER..)?).ok()?;
    let device = &answer["result"];
    // As in "L510E(EU)", whose region says nothing about the device.
    let model = device["device_model"].as_str()?.split('(').next()?;
    Some(Found {
        ip,
        mac: device["mac"].as_str()?.to_string(),
        kind: Kind::of(device["device_type"].as_str()?, model)?,
        model: model.to_string(),
    })
}
