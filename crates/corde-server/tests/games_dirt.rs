//! DiRT Rally 2.0 is found like the other games (ADR 0020 § J): a server started with
//! `--source auto` and no game waits; when a (fake) game sends the packets of a stage to
//! the port Corde listens on — this machine only —, the game is detected, shown, recorded,
//! and each run of the stage is a lap with the time of the game. A copy of the packets is
//! kept in the data folder.
//!
//! The game is played by `corde_dirt::fake`, sent over real datagrams. What happens when
//! the game stops sending (a pause, then the stage left) is in the tests of the source
//! (`dirt_frames.rs`), where the waits can be short.

use corde_dirt::fake::FakeDirtStage;
use corde_server::{Server, ServerConfig, SourceKind};
use serde_json::Value;
use std::net::{IpAddr, SocketAddr, UdpSocket};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::sync::oneshot;

fn temp_dir(tag: &str) -> PathBuf {
    std::env::temp_dir().join(format!(
        "corde-dirt-e2e-{tag}-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ))
}

async fn get(url: String) -> (u16, Value) {
    tokio::task::spawn_blocking(move || {
        let agent: ureq::Agent = ureq::config::Config::builder()
            .http_status_as_error(false)
            .proxy(None)
            .build()
            .new_agent();
        let mut resp = agent.get(&url).call().expect("GET");
        let status = resp.status().as_u16();
        let text = resp.body_mut().read_to_string().unwrap_or_default();
        (status, serde_json::from_str(&text).unwrap_or(Value::Null))
    })
    .await
    .unwrap()
}

async fn wait_for(
    what: &str,
    timeout: Duration,
    mut check: impl AsyncFnMut() -> Option<Value>,
) -> Value {
    let deadline = Instant::now() + timeout;
    loop {
        if let Some(v) = check().await {
            return v;
        }
        assert!(Instant::now() < deadline, "timeout waiting for {what}");
        tokio::time::sleep(Duration::from_millis(200)).await;
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn dirt_rally_2_is_heard_and_its_runs_are_laps() {
    let data_dir = temp_dir("data");
    let game_dir = temp_dir("game");
    // A port of this machine nobody uses: the one the game is told to send to.
    let port = {
        let probe = UdpSocket::bind("127.0.0.1:0").unwrap();
        probe.local_addr().unwrap().port()
    };
    let server = Server::bind(ServerConfig {
        port: 0,
        bind: Some(IpAddr::from([127, 0, 0, 1])),
        source: SourceKind::Auto,
        // No other game here.
        lmu_shm: Some(game_dir.join("no-lmu")),
        acc_shm: Some(game_dir.join("no-acc")),
        rf2_shm: Some(game_dir.join("no-rf2")),
        iracing_shm: Some(game_dir.join("no-iracing")),
        dirt_udp_port: port,
        data_dir: Some(data_dir.clone()),
        record_rate: 20.0,
        no_import: true,
        no_game_api: true,
        sync_interval_s: 0,
        ..Default::default()
    })
    .await
    .expect("bind");
    let addr: SocketAddr = server.local_addr();
    let base = format!("http://{addr}");
    let (stop, stop_rx) = oneshot::channel::<()>();
    let task = tokio::spawn(server.run(async move {
        let _ = stop_rx.await;
    }));

    // No game: Corde waits, and says why this game is not read.
    let st = wait_for("the first look", Duration::from_secs(15), async || {
        let (_, v) = get(format!("{base}/api/status")).await;
        v["last_error"]
            .as_str()
            .is_some_and(|e| e.contains("DiRT Rally 2.0"))
            .then_some(v)
    })
    .await;
    assert_eq!(st["connected"], false, "{st}");
    assert_eq!(st["game"], "unknown", "{st}");
    assert!(
        st["last_error"]
            .as_str()
            .unwrap()
            .contains("DiRT Rally 2.0 : le jeu n'envoie rien"),
        "{st}"
    );

    // The game: a short stage (12 s), 3 s on the start line, 5 s after the finish, then
    // the stage is restarted.
    let fake = FakeDirtStage {
        wait_s: 3.0,
        run_s: 12.0,
        roll_s: 2.0,
        stand_s: 3.0,
        length_m: 400.0,
        ..FakeDirtStage::default()
    };
    let quit = Arc::new(AtomicBool::new(false));
    let sender = {
        let quit = Arc::clone(&quit);
        std::thread::spawn(move || {
            let socket = UdpSocket::bind("127.0.0.1:0").expect("socket");
            let start = Instant::now();
            while !quit.load(Ordering::Relaxed) {
                let packet = fake.at(start.elapsed().as_secs_f64()).to_bytes();
                let _ = socket.send_to(&packet, ("127.0.0.1", port));
                std::thread::sleep(Duration::from_millis(16));
            }
        })
    };

    // Detected, without anything being asked of Corde.
    let st = wait_for(
        "the game to be detected",
        Duration::from_secs(15),
        async || {
            let (_, v) = get(format!("{base}/api/status")).await;
            (v["connected"] == true).then_some(v)
        },
    )
    .await;
    assert_eq!(st["game"], "dirt_rally2", "{st}");
    assert_eq!(st["source"], "dirt-udp", "{st}");

    // Recorded like any session; two runs, two laps.
    let rec = wait_for("recording to start", Duration::from_secs(20), async || {
        let (_, v) = get(format!("{base}/api/recording")).await;
        (v["recording"] == true && v["session_id"].is_string()).then_some(v)
    })
    .await;
    let id = rec["session_id"].as_str().unwrap().to_string();
    let detail = wait_for("two runs", Duration::from_secs(90), async || {
        let (code, v) = get(format!("{base}/api/sessions/{id}")).await;
        assert_eq!(code, 200, "{v}");
        (v["laps"].as_array().map(|l| l.len()).unwrap_or(0) >= 2).then_some(v)
    })
    .await;
    assert_eq!(detail["game"], "dirt_rally2", "{detail}");
    // Nothing in a packet names the stage or the car: its length, its rev limit.
    assert_eq!(detail["track_name"], "0.40 km");
    assert_eq!(detail["vehicle_model"], "7800 rpm");
    let laps = detail["laps"].as_array().unwrap();
    // Every lap of the session is a run that finished, with the clock of the game: the
    // waits on the start line and after the finish are not laps.
    for lap in laps {
        assert_eq!(lap["timed_by_game"], true, "{lap}");
        assert_eq!(lap["valid"], true, "{lap}");
        let time = lap["lap_time_s"].as_f64().unwrap();
        assert!((12.0..=12.5).contains(&time), "{lap}");
    }

    // A copy of the packets is kept in the data folder, and nowhere else.
    let kept = corde_dirt::capture::files(&data_dir.join("diagnostics/dirt-rally-2"));
    assert_eq!(kept.len(), 1, "{kept:?}");

    quit.store(true, Ordering::Relaxed);
    sender.join().unwrap();
    let _ = stop.send(());
    tokio::time::timeout(Duration::from_secs(15), task)
        .await
        .expect("server stops")
        .expect("join")
        .expect("run ok");
    // Stopped: the port is given back.
    assert!(UdpSocket::bind(("127.0.0.1", port)).is_ok());
    let _ = std::fs::remove_dir_all(&data_dir);
    let _ = std::fs::remove_dir_all(&game_dir);
}
