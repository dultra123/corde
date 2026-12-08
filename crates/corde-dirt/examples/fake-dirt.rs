//! Plays a fake DiRT Rally 2.0 stage: sends its packets to a port of this machine, the
//! way the game does — for developing without the game.
//!
//! ```text
//! cargo run -p corde-dirt --example fake-dirt -- [port] [stage seconds]
//! corde-server --source dirt
//! ```

use corde_dirt::fake::FakeDirtStage;
use corde_dirt::DEFAULT_PORT;
use std::net::UdpSocket;
use std::time::{Duration, Instant};

fn main() {
    let mut args = std::env::args().skip(1);
    let port: u16 = args
        .next()
        .and_then(|v| v.parse().ok())
        .unwrap_or(DEFAULT_PORT);
    let run_s = args.next().and_then(|v| v.parse().ok()).unwrap_or(95.0);
    let fake = FakeDirtStage {
        run_s,
        ..FakeDirtStage::default()
    };
    let socket = UdpSocket::bind("127.0.0.1:0").expect("socket");
    println!(
        "Faux DiRT Rally 2.0 vers 127.0.0.1:{port} (une spéciale en {run_s} s, relancée sans fin). Ctrl+C pour arrêter."
    );
    let start = Instant::now();
    loop {
        let packet = fake.at(start.elapsed().as_secs_f64()).to_bytes();
        // Nobody listening is not an error: the game does not care either.
        let _ = socket.send_to(&packet, ("127.0.0.1", port));
        std::thread::sleep(Duration::from_millis(16));
    }
}
