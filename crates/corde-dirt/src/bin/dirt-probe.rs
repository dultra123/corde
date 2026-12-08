//! `dirt-probe` — what DiRT Rally 2.0 sends, as Corde hears it.
//!
//! ```text
//! dirt-probe [--port N] [--seconds N] [--dump DOSSIER]   listen, one line a second
//! dirt-probe --read FICHIER [--csv]                       read a copy of packets back
//! ```
//!
//! Listening is what the application does: on `127.0.0.1` only, without ever answering.
//! Close Corde first — a port has one listener. `--dump` keeps a copy of the packets
//! (one every 50 ms) in a folder; a packet holds no name and nothing about the driver.
//! `--read` reads such a copy, or one kept by the application
//! (`<data-dir>/diagnostics/dirt-rally-2/`): what the game did, the runs Corde counts;
//! `--csv` writes every number of every packet instead.

use corde_core::LapTracker;
use corde_dirt::capture::{self, Capture};
use corde_dirt::packet::FIELDS;
use corde_dirt::{DirtConverter, Packet, DEFAULT_PORT, PACKET_SIZE};
use std::collections::BTreeMap;
use std::net::{Ipv4Addr, UdpSocket};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

fn usage() -> ! {
    eprintln!(
        "usage : dirt-probe [--port N] [--seconds N] [--dump DOSSIER]\n        dirt-probe --read FICHIER [--csv]"
    );
    std::process::exit(2);
}

fn line(p: &Packet) -> String {
    format!(
        "chrono {:8.3} s · distance {:8.1} m / {:.0} m · {:5.1} km/h · rapport {} · {:5.0} tr/min (max {:.0}) · dernier temps {:.3} s",
        p.stage_time_s,
        p.stage_distance_m,
        p.track_length_m,
        p.speed_ms * 3.6,
        p.gear(),
        p.rpm,
        p.max_rpm,
        p.last_time_s
    )
}

fn listen(port: u16, seconds: u64, dump: Option<&Path>) {
    let socket = match UdpSocket::bind((Ipv4Addr::LOCALHOST, port)) {
        Ok(s) => s,
        Err(e) => {
            eprintln!(
                "Écoute impossible sur le port {port} de ce PC : {e}\n(Corde est-il ouvert ? Un port n'a qu'un auditeur.)"
            );
            std::process::exit(1);
        }
    };
    socket
        .set_read_timeout(Some(Duration::from_millis(200)))
        .expect("délai de lecture");
    println!("Écoute sur 127.0.0.1:{port} pendant {seconds} s (rien n'est jamais envoyé).");
    let mut capture = dump.and_then(Capture::open);
    if dump.is_some() && capture.is_none() {
        eprintln!("Copie impossible dans ce dossier : on continue sans.");
    }
    let start = Instant::now();
    let mut sizes: BTreeMap<usize, u64> = BTreeMap::new();
    let mut newest: Option<Packet> = None;
    let mut refused: Option<String> = None;
    let mut said = 0;
    let mut buf = [0u8; 2048];
    while start.elapsed() < Duration::from_secs(seconds) {
        if let Ok((size, _)) = socket.recv_from(&mut buf) {
            *sizes.entry(size).or_default() += 1;
            match Packet::parse(&buf[..size]) {
                Ok(p) => {
                    if let Some(c) = capture.as_mut() {
                        c.push(&buf[..size]);
                    }
                    newest = Some(p);
                }
                Err(e) => refused = Some(e.to_string()),
            }
        }
        let second = start.elapsed().as_secs();
        if second > said {
            said = second;
            match &newest {
                Some(p) if p.is_blank() => println!("{second:3} s  paquets sans épreuve (menus)"),
                Some(p) => println!("{second:3} s  {}", line(p)),
                None => println!("{second:3} s  rien"),
            }
        }
    }
    if let Some(mut c) = capture {
        c.flush();
    }
    println!();
    if sizes.is_empty() {
        println!(
            "Rien reçu. Le jeu n'envoie que pendant une épreuve, hors pause, et seulement si son\nfichier de configuration le dit (docs/JEUX.md)."
        );
        std::process::exit(1);
    }
    for (size, n) in &sizes {
        let what = if *size == PACKET_SIZE {
            "la taille attendue"
        } else {
            "pas la taille attendue"
        };
        println!("{n} datagramme(s) de {size} octets ({what})");
    }
    if let Some(why) = refused {
        println!("Dernier refus : {why}");
    }
}

fn read(file: &Path, csv: bool) {
    let bytes = match std::fs::read(file) {
        Ok(b) => b,
        Err(e) => {
            eprintln!("Lecture impossible : {e}");
            std::process::exit(1);
        }
    };
    let records = capture::read(&bytes);
    if csv {
        let head: Vec<String> = (0..FIELDS).map(|i| format!("f{i}")).collect();
        println!("ms,{}", head.join(","));
        for (ms, datagram) in &records {
            let values: Vec<String> = datagram
                .chunks_exact(4)
                .map(|c| f32::from_le_bytes([c[0], c[1], c[2], c[3]]).to_string())
                .collect();
            println!("{ms},{}", values.join(","));
        }
        return;
    }
    let span = records.last().map_or(0, |r| r.0);
    println!(
        "{} paquet(s) sur {:.1} s",
        records.len(),
        f64::from(span) / 1000.0
    );
    let mut conv = DirtConverter::new();
    let mut tracker = LapTracker::new();
    let mut before: Option<Packet> = None;
    let mut frozen: Option<(u32, f32)> = None;
    let mut refused = 0;
    for (ms, datagram) in &records {
        let Ok(p) = Packet::parse(datagram) else {
            refused += 1;
            continue;
        };
        let at = f64::from(*ms) / 1000.0;
        if let Some(b) = &before {
            if (p.track_length_m - b.track_length_m).abs() > 0.05 {
                println!(
                    "{at:9.2} s  longueur : {:.1} m → {:.1} m",
                    b.track_length_m, p.track_length_m
                );
            }
            if (p.last_time_s - b.last_time_s).abs() > 0.0005 {
                println!(
                    "{at:9.2} s  dernier temps publié : {:.3} s → {:.3} s",
                    b.last_time_s, p.last_time_s
                );
            }
            if b.stage_time_s <= 0.0005 && p.stage_time_s > 0.0005 {
                println!(
                    "{at:9.2} s  le chrono quitte zéro (distance {:.1} m)",
                    p.stage_distance_m
                );
            }
            if p.stage_time_s < b.stage_time_s - 0.0005 {
                println!(
                    "{at:9.2} s  le chrono recule : {:.3} s → {:.3} s (distance {:.1} m)",
                    b.stage_time_s, p.stage_time_s, p.stage_distance_m
                );
            }
            let stopped = p.stage_time_s > 0.0005 && p.stage_time_s == b.stage_time_s;
            match (stopped, frozen) {
                (true, None) => frozen = Some((*ms, p.stage_distance_m)),
                (false, Some((since, from))) => {
                    println!(
                        "{:9.2} s  chrono arrêté {:.2} s à {:.3} s (la voiture a roulé {:.1} m)",
                        f64::from(since) / 1000.0,
                        f64::from(*ms - since) / 1000.0,
                        b.stage_time_s,
                        b.stage_distance_m - from
                    );
                    frozen = None;
                }
                _ => {}
            }
        } else {
            println!("{at:9.2} s  {}", line(&p));
        }
        let f = conv.frame(&p, Duration::from_millis(u64::from(*ms)), true, "probe");
        for lap in tracker.feed(&f) {
            println!(
                "{at:9.2} s  → passage compté par Corde : n° {}, {:.3} s, {}",
                lap.lap_number,
                lap.lap_time_s,
                if lap.timed_by_game {
                    "temps du jeu"
                } else {
                    "sans temps"
                }
            );
        }
        before = Some(p);
    }
    if let Some(p) = &before {
        println!("{:9.2} s  {}", f64::from(span) / 1000.0, line(p));
    }
    if refused > 0 {
        println!("{refused} enregistrement(s) illisible(s)");
    }
}

fn main() {
    let mut args = std::env::args().skip(1);
    let mut port = DEFAULT_PORT;
    let mut seconds = 20u64;
    let mut dump: Option<PathBuf> = None;
    let mut file: Option<PathBuf> = None;
    let mut csv = false;
    while let Some(a) = args.next() {
        match a.as_str() {
            "--port" => {
                port = args
                    .next()
                    .and_then(|v| v.parse().ok())
                    .unwrap_or_else(|| usage())
            }
            "--seconds" => {
                seconds = args
                    .next()
                    .and_then(|v| v.parse().ok())
                    .unwrap_or_else(|| usage())
            }
            "--dump" => dump = Some(args.next().map(PathBuf::from).unwrap_or_else(|| usage())),
            "--read" => file = Some(args.next().map(PathBuf::from).unwrap_or_else(|| usage())),
            "--csv" => csv = true,
            _ => usage(),
        }
    }
    match file {
        Some(file) => read(&file, csv),
        None => listen(port, seconds, dump.as_deref()),
    }
}
