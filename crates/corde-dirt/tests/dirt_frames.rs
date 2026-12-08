//! DiRT Rally 2.0: from its packets to what Corde does with them — each run of a stage as
//! one lap, through the real lap tracker — and the listening itself, over real datagrams
//! of this machine.

use corde_core::{LapTracker, SourceError, TelemetrySource};
use corde_dirt::fake::{FakeDirtStage, Finish};
use corde_dirt::{capture, DirtConverter, DirtSource, DirtSourceConfig, Packet, SOURCE_ID};
use corde_protocol::{GameId, GamePhase, LapNote, LapRecord, TelemetryFrame};
use std::net::UdpSocket;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

const HZ: f64 = 60.0;

/// Drives `seconds` at 60 packets a second through the converter and the lap tracker;
/// `packet` may change what the game sends at a given time (`None`: it sends nothing).
fn drive_with(
    from: f64,
    seconds: f64,
    packet: impl Fn(f64) -> Option<Packet>,
) -> (Vec<LapRecord>, Vec<TelemetryFrame>) {
    let mut conv = DirtConverter::new();
    let mut tracker = LapTracker::new();
    let mut laps = Vec::new();
    let mut frames = Vec::new();
    let mut last = None;
    for i in 0..=(seconds * HZ) as u64 {
        let t = from + i as f64 / HZ;
        let now = Duration::from_secs_f64(t);
        let f = match (packet(t), last) {
            (Some(p), _) => {
                last = Some(p);
                conv.frame(&p, now, true, "test")
            }
            // Silence: the source shows the last packet again, as a pause.
            (None, Some(p)) => conv.frame(&p, now, false, "test"),
            (None, None) => continue,
        };
        laps.extend(tracker.feed(&f));
        frames.push(f);
    }
    (laps, frames)
}

fn drive(fake: &FakeDirtStage, seconds: f64) -> (Vec<LapRecord>, Vec<TelemetryFrame>) {
    drive_with(0.0, seconds, |t| Some(fake.at(t)))
}

fn at(frames: &[TelemetryFrame], t: f64) -> &TelemetryFrame {
    &frames[(t * HZ).round() as usize]
}

fn temp_dir(tag: &str) -> std::path::PathBuf {
    std::env::temp_dir().join(format!(
        "corde-dirt-{tag}-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ))
}

#[test]
fn a_frame_carries_what_the_packet_says() {
    let fake = FakeDirtStage::default();
    let (_, frames) = drive(&fake, 6.0 + 23.75);
    // On the start line: no run yet, the car « in the pits ».
    let line = at(&frames, 4.0).player.as_ref().unwrap();
    assert_eq!(line.lap.lap_number, -1);
    assert!(line.in_pits);
    assert_eq!(line.lap.current_lap_s, 0.0);
    assert_eq!(line.lap.lap_fraction, 0.0);

    // A quarter of the stage.
    let f = frames.last().unwrap();
    let s = &f.session;
    assert_eq!(f.source, "test");
    assert_eq!(s.game, GameId::DirtRally2);
    // Nothing names the stage or the car: its length, its rev limit.
    assert_eq!(s.track_name, "4.94 km");
    assert_eq!(s.track_length_m, 4937.0);
    assert_eq!(s.phase, GamePhase::Green);
    assert!(s.in_realtime);
    assert_eq!(s.num_vehicles, 1);
    assert!((s.elapsed_s - 29.75).abs() < 0.02);
    let p = f.player.as_ref().unwrap();
    assert_eq!(p.vehicle_model, "7800 rpm");
    assert_eq!(p.lap.lap_number, 0);
    assert_eq!(p.lap.laps_completed, 0);
    assert!(!p.in_pits);
    assert!((p.lap.current_lap_s - 23.75).abs() < 0.02);
    assert!((p.lap.lap_fraction - 0.25).abs() < 1e-3);
    assert!((p.lap.lap_dist_m - 4937.0 / 4.0).abs() < 1.0);
    assert!((p.lap.lap_start_s - 6.0).abs() < 0.05);
    assert_eq!(p.lap.last_lap_s, None);
    assert_eq!(p.lap.count_lap_flag, Some(2));
    assert!((p.motion.speed_kmh - 4937.0 / 95.0 * 3.6).abs() < 0.01);
    assert_eq!(p.engine.gear, 4);
    assert_eq!(p.engine.rpm, 6200.0);
    assert_eq!(p.engine.max_rpm, 7800.0);
    assert_eq!(p.engine.max_gears, 6);
    assert!((p.inputs.throttle - 0.85).abs() < 1e-6);
    // The game gives its wheels rear left, rear right, front left, front right; Corde
    // front left, front right, rear left, rear right.
    let brakes: Vec<f32> = p.wheels.iter().map(|w| w.brake_temp_c).collect();
    assert_eq!(brakes, [320.0, 318.0, 210.0, 215.0]);
    assert!(
        (p.wheels[0].pressure_kpa - 27.0 * 6.894_757).abs() < 0.01,
        "psi → kPa"
    );
    assert!(
        (p.wheels[0].susp_deflection_m - 0.012).abs() < 1e-6,
        "mm → m"
    );
    assert_eq!(p.place, 1);
    assert_eq!(p.gaps.car_ahead_s, None);
    assert_eq!(f.standings.len(), 1);
    assert_eq!(f.standings[0].lap_fraction, p.lap.lap_fraction);
    assert!(f.standings[0].is_player);
}

/// Nobody could say how the game tells that a stage is finished: whichever way it does,
/// the run is a lap with the time of the game.
#[test]
fn each_run_is_a_lap_however_the_game_says_the_finish() {
    let a_packet = (1.0 / HZ + 1e-3) as f32;
    for (finish, slack) in [
        (Finish::Publishes, 0.0f32),
        (Finish::ClockStops, 0.0),
        // The last time the clock showed before it went back to zero.
        (Finish::ClockResets, a_packet),
        // The time when the length of the stage was reached.
        (Finish::Nothing, a_packet),
    ] {
        let fake = FakeDirtStage {
            finish,
            ..FakeDirtStage::default()
        };
        let (laps, frames) = drive(&fake, 2.0 * fake.cycle_s() + 30.0);
        assert_eq!(laps.len(), 2, "{finish:?}: {laps:#?}");
        for (k, lap) in laps.iter().enumerate() {
            assert!(lap.timed_by_game && lap.valid, "{finish:?}: {lap:#?}");
            let time = fake.run_time_s(k as u64) as f32;
            assert!(
                (lap.lap_time_s - time).abs() <= slack,
                "{finish:?}: {} for {time}",
                lap.lap_time_s
            );
            assert!(!lap.in_lap && !lap.out_lap, "{finish:?}: {lap:#?}");
            assert_eq!(lap.note, None, "{finish:?}");
            assert!(
                (lap.top_speed_kmh - 187.1).abs() < 0.6,
                "{finish:?}: {lap:#?}"
            );
        }
        assert_eq!(
            laps.iter().map(|l| l.lap_number).collect::<Vec<_>>(),
            [0, 1],
            "{finish:?}"
        );
        // After the finish and back on the line: the time stays, nothing is running.
        let stopped = at(&frames, 6.0 + 95.0 + 7.0).player.as_ref().unwrap();
        assert!(stopped.in_pits, "{finish:?}");
        assert_eq!(stopped.lap.laps_completed, 1, "{finish:?}");
        assert!(
            (stopped.lap.last_lap_s.unwrap() - 95.0).abs() <= slack,
            "{finish:?}"
        );
        assert_eq!(stopped.lap.best_lap_s, stopped.lap.last_lap_s, "{finish:?}");
        assert_eq!(stopped.lap.current_lap_s, 0.0, "{finish:?}");
        assert_eq!(stopped.lap.count_lap_flag, Some(0), "{finish:?}");
        // The second run, a quarter of a second slower: the best stays the first.
        let second = at(&frames, fake.cycle_s() + 6.0 + 40.0)
            .player
            .as_ref()
            .unwrap();
        assert_eq!(second.lap.lap_number, 1, "{finish:?}");
        assert!((second.lap.current_lap_s - 40.0).abs() < 0.02, "{finish:?}");
        assert!(!second.in_pits, "{finish:?}");
        let end = frames.last().unwrap().player.as_ref().unwrap();
        assert_eq!(end.lap.laps_completed, 2, "{finish:?}");
        assert!(
            (end.lap.last_lap_s.unwrap() - 95.25).abs() <= slack,
            "{finish:?}"
        );
        assert!(
            (end.lap.best_lap_s.unwrap() - 95.0).abs() <= slack,
            "{finish:?}"
        );
    }
}

#[test]
fn a_distance_that_does_not_read_zero_on_the_start_line_changes_nothing() {
    for finish in [Finish::ClockStops, Finish::Nothing, Finish::ClockResets] {
        let fake = FakeDirtStage {
            finish,
            start_m: 260.0,
            ..FakeDirtStage::default()
        };
        let (laps, frames) = drive(&fake, fake.cycle_s() + 30.0);
        assert_eq!(laps.len(), 1, "{finish:?}: {laps:#?}");
        assert!(laps[0].timed_by_game && laps[0].valid, "{finish:?}");
        assert!(
            (laps[0].lap_time_s - 95.0).abs() < 0.02,
            "{finish:?}: {laps:#?}"
        );
        let half = at(&frames, 6.0 + 47.5).player.as_ref().unwrap();
        assert!((half.lap.lap_fraction - 0.5).abs() < 1e-3, "{finish:?}");
    }
}

#[test]
fn a_run_given_up_is_a_lap_without_a_time() {
    let fake = FakeDirtStage {
        gives_up_after_s: Some(40.0),
        ..FakeDirtStage::default()
    };
    let (laps, frames) = drive(&fake, 6.0 + 40.0 + fake.cycle_s() + 30.0);
    assert_eq!(laps.len(), 2, "{laps:#?}");
    let (gave_up, finished) = (&laps[0], &laps[1]);
    assert_eq!(gave_up.note, Some(LapNote::Aborted));
    assert!(!gave_up.valid && !gave_up.timed_by_game);
    assert!((gave_up.lap_time_s - 40.0).abs() < 0.1, "{gave_up:#?}");
    assert!(finished.valid && finished.timed_by_game);
    assert_eq!(finished.lap_time_s, 95.0);
    // The run given up never counted.
    let last = frames.last().unwrap().player.as_ref().unwrap();
    assert_eq!(last.lap.laps_completed, 1);
    assert_eq!(last.lap.best_lap_s, Some(95.0));
}

#[test]
fn a_run_given_up_near_the_end_is_never_timed_by_corde() {
    // Restarted at 95 % of the stage: no time of the game, so no time at all.
    let fake = FakeDirtStage {
        gives_up_after_s: Some(90.25),
        ..FakeDirtStage::default()
    };
    let (laps, _) = drive(&fake, 6.0 + 90.25 + fake.cycle_s() + 30.0);
    assert_eq!(laps.len(), 2, "{laps:#?}");
    assert!(!laps[0].valid && !laps[0].timed_by_game, "{laps:#?}");
    assert!(laps[1].valid && laps[1].timed_by_game);
    assert_eq!(laps[1].lap_time_s, 95.0);
}

#[test]
fn a_stage_joined_on_the_way_is_not_timed_the_next_one_is() {
    let fake = FakeDirtStage::default();
    // Corde starts 40 s into the first run: it never saw the start line.
    let (laps, frames) = drive_with(46.0, 2.0 * fake.cycle_s(), |t| Some(fake.at(t)));
    assert_eq!(laps.len(), 1, "{laps:#?}");
    assert!(laps[0].timed_by_game && laps[0].valid);
    assert_eq!(laps[0].lap_time_s, 95.25);
    let first = frames[60].player.as_ref().unwrap();
    assert!(first.in_pits, "not in a run Corde saw start");
    assert_eq!(first.lap.lap_number, -1);
}

#[test]
fn a_pause_is_not_a_finish() {
    let fake = FakeDirtStage::default();
    // The game sends nothing for twenty seconds, forty seconds into the run, and goes on
    // where it was.
    let (laps, frames) = drive_with(0.0, fake.cycle_s() + 20.0 + 10.0, |t| {
        let run = t - 6.0;
        if (40.0..60.0).contains(&run) {
            None
        } else if run >= 60.0 {
            Some(fake.at(t - 20.0))
        } else {
            Some(fake.at(t))
        }
    });
    assert_eq!(laps.len(), 1, "{laps:#?}");
    assert!(laps[0].timed_by_game && laps[0].valid, "{laps:#?}");
    assert_eq!(laps[0].lap_time_s, 95.0);
    let paused = at(&frames, 6.0 + 50.0);
    assert_eq!(paused.session.phase, GamePhase::Paused);
    let p = paused.player.as_ref().unwrap();
    assert!(!p.in_pits);
    assert!(
        (p.lap.current_lap_s - 40.0).abs() < 0.03,
        "the clock of the game, stopped"
    );
    assert_eq!(p.lap.laps_completed, 0);

    // The same when the game goes on sending the same packet while paused: the clock is
    // stopped, but the car does not roll.
    let (laps, _) = drive_with(0.0, fake.cycle_s() + 20.0 + 10.0, |t| {
        let run = t - 6.0;
        Some(fake.at(if (40.0..60.0).contains(&run) {
            46.0
        } else if run >= 60.0 {
            t - 20.0
        } else {
            t
        }))
    });
    assert_eq!(laps.len(), 1, "{laps:#?}");
    assert_eq!(laps[0].lap_time_s, 95.0);
}

#[test]
fn another_stage_is_another_place_and_other_runs() {
    let first = FakeDirtStage::default();
    let second = FakeDirtStage {
        length_m: 11_820.0,
        max_rpm: 8500.0,
        run_s: 300.0,
        ..FakeDirtStage::default()
    };
    let change = first.cycle_s() + 2.0;
    let (laps, frames) = drive_with(0.0, change + 60.0, |t| {
        Some(if t < change {
            first.at(t)
        } else {
            second.at(t - change)
        })
    });
    assert_eq!(laps.len(), 1, "{laps:#?}");
    let before = at(&frames, change - 1.0);
    assert_eq!(before.session.track_name, "4.94 km");
    assert_eq!(before.player.as_ref().unwrap().lap.laps_completed, 1);
    let after = at(&frames, change + 3.0);
    assert_eq!(after.session.track_name, "11.82 km");
    let p = after.player.as_ref().unwrap();
    assert_eq!(p.vehicle_model, "8500 rpm");
    assert_eq!(p.lap.laps_completed, 0);
    assert_eq!(p.lap.lap_number, -1);
    assert_eq!(p.lap.best_lap_s, None);
    // The session clock goes on.
    assert!(after.session.elapsed_s > before.session.elapsed_s);
    // Before a stage is loaded the game gives no length: no name.
    assert_eq!(DirtConverter::stage_name(0.0), "");
    assert_eq!(DirtConverter::car_name(0.0), "");
}

/// A rallycross race: laps follow each other, the game publishes each lap's time and its
/// clock starts again.
#[test]
fn the_laps_of_a_race_follow_each_other() {
    let lap_s = 60.0;
    let (laps, frames) = drive_with(0.0, 5.0 + 3.0 * lap_s + 10.0, |t| {
        let race = t - 5.0;
        let n = (race / lap_s).floor().max(0.0);
        let into = (race - n * lap_s).max(0.0);
        Some(Packet {
            stage_time_s: into as f32,
            stage_distance_m: (into / lap_s * 1000.0) as f32,
            speed_ms: if race > 0.0 {
                1000.0 / lap_s as f32
            } else {
                0.0
            },
            lap: n as f32,
            rpm: 5000.0,
            max_rpm: 8000.0,
            total_laps: 6.0,
            track_length_m: 1000.0,
            // What the game publishes, within what Corde measures between two lines.
            last_time_s: if n >= 1.0 {
                lap_s as f32 + 0.25 * (n as f32 - 1.0)
            } else {
                0.0
            },
            ..Packet::default()
        })
    });
    assert_eq!(laps.len(), 3, "{laps:#?}");
    for (k, lap) in laps.iter().enumerate() {
        assert!(lap.timed_by_game && lap.valid, "{lap:#?}");
        assert_eq!(lap.lap_time_s, 60.0 + 0.25 * k as f32);
        assert_eq!(lap.lap_number, k as i32);
    }
    let end = frames.last().unwrap().player.as_ref().unwrap();
    assert_eq!(end.lap.laps_completed, 3);
    assert_eq!(end.lap.lap_number, 3);
    assert!(!end.in_pits);
    assert!((end.lap.current_lap_s - 10.0).abs() < 0.03);
}

// ---------------------------------------------------------------------------------------
// The listening.

/// A fake game sending its packets to a port of this machine.
struct Game {
    sending: Arc<AtomicBool>,
    quit: Arc<AtomicBool>,
    socket: UdpSocket,
    thread: Option<std::thread::JoinHandle<()>>,
}

impl Game {
    /// Sends what `payload` gives every 5 ms, from a start `from` seconds into the stage.
    fn start(port: u16, payload: impl Fn(f64) -> Vec<u8> + Send + 'static) -> Self {
        let socket = UdpSocket::bind("127.0.0.1:0").unwrap();
        let sending = Arc::new(AtomicBool::new(true));
        let quit = Arc::new(AtomicBool::new(false));
        let thread = {
            let (sending, quit, socket) = (
                Arc::clone(&sending),
                Arc::clone(&quit),
                socket.try_clone().unwrap(),
            );
            std::thread::spawn(move || {
                let start = Instant::now();
                while !quit.load(Ordering::Relaxed) {
                    if sending.load(Ordering::Relaxed) {
                        let bytes = payload(start.elapsed().as_secs_f64());
                        let _ = socket.send_to(&bytes, ("127.0.0.1", port));
                    }
                    std::thread::sleep(Duration::from_millis(5));
                }
            })
        };
        Self {
            sending,
            quit,
            socket,
            thread: Some(thread),
        }
    }

    fn stage(port: u16, fake: FakeDirtStage, from: f64) -> Self {
        Self::start(port, move |t| fake.at(from + t).to_bytes())
    }
}

impl Drop for Game {
    fn drop(&mut self) {
        self.quit.store(true, Ordering::Relaxed);
        if let Some(t) = self.thread.take() {
            let _ = t.join();
        }
    }
}

/// A source listening on a port of its own, and that port.
fn listening(cfg: DirtSourceConfig) -> (DirtSource, u16) {
    let mut source = DirtSource::with_config(DirtSourceConfig { port: 0, ..cfg });
    // Nothing is sent yet: not available.
    let err = source.connect().unwrap_err();
    assert!(
        matches!(&err, SourceError::NotAvailable(why) if why.contains("n'envoie rien")),
        "{err}"
    );
    let addr = source.local_addr().expect("listening");
    assert!(addr.ip().is_loopback(), "this machine only: {addr}");
    (source, addr.port())
}

fn connect_within(source: &mut DirtSource, timeout: Duration) -> Result<(), String> {
    let deadline = Instant::now() + timeout;
    loop {
        match source.connect() {
            Ok(()) => return Ok(()),
            Err(e) if Instant::now() >= deadline => return Err(e.to_string()),
            Err(_) => std::thread::sleep(Duration::from_millis(50)),
        }
    }
}

/// Polls until `enough` says so; the frames read.
fn poll_until(
    source: &mut DirtSource,
    timeout: Duration,
    mut enough: impl FnMut(&[TelemetryFrame]) -> bool,
) -> Result<Vec<TelemetryFrame>, SourceError> {
    let deadline = Instant::now() + timeout;
    let mut frames = Vec::new();
    while !enough(&frames) {
        assert!(
            Instant::now() < deadline,
            "timeout: {} frames",
            frames.len()
        );
        match source.poll()? {
            Some(f) => frames.push(f),
            None => std::thread::sleep(source.poll_interval()),
        }
    }
    Ok(frames)
}

#[test]
fn the_source_hears_the_game_on_this_machine_and_never_answers() {
    // A source that would wait three seconds for a packet once something talks.
    let (mut source, port) = listening(DirtSourceConfig {
        connect_wait: Duration::from_secs(3),
        ..DirtSourceConfig::default()
    });
    assert_eq!(source.info().game, GameId::DirtRally2);
    assert_eq!(source.info().id, SOURCE_ID);
    assert!(matches!(source.poll(), Err(SourceError::NotAvailable(_))));
    // Nothing is waiting: it answers at once, without that wait.
    let asked = Instant::now();
    assert!(source.connect().is_err());
    assert!(asked.elapsed() < Duration::from_secs(2), "no waiting");

    // The game, 20 s into a run.
    let game = Game::stage(port, FakeDirtStage::default(), 26.0);
    connect_within(&mut source, Duration::from_secs(10)).expect("the game is heard");
    let frames = poll_until(&mut source, Duration::from_secs(10), |f| f.len() >= 50).unwrap();
    let first = &frames[0];
    assert_eq!(first.source, SOURCE_ID);
    assert_eq!(first.session.game, GameId::DirtRally2);
    assert_eq!(first.session.track_name, "4.94 km");
    assert_eq!(first.session.phase, GamePhase::Green);
    let last = frames.last().unwrap();
    assert!(last.seq > first.seq);
    let (a, b) = (
        first.player.as_ref().unwrap().lap.lap_dist_m,
        last.player.as_ref().unwrap().lap.lap_dist_m,
    );
    // Joined on the way: not a run yet, but the car is seen driving.
    assert_eq!((a, b), (0.0, 0.0));
    assert!(last.player.as_ref().unwrap().motion.speed_kmh > 180.0);
    assert!(last.session.elapsed_s > first.session.elapsed_s);
    // At most a hundred frames a second, whatever the game sends.
    let span = last.session.elapsed_s - first.session.elapsed_s;
    assert!(span >= 49.0 / 110.0, "{span} s for 50 frames");

    // Nothing ever came back to the game.
    game.socket
        .set_read_timeout(Some(Duration::from_millis(300)))
        .unwrap();
    let mut buf = [0u8; 64];
    let got = game.socket.recv_from(&mut buf);
    assert!(got.is_err(), "the source answered: {got:?}");

    // Closing frees the port.
    source.disconnect();
    assert!(source.local_addr().is_none());
    assert!(UdpSocket::bind(("127.0.0.1", port)).is_ok());
}

#[test]
fn silence_is_a_pause_then_the_stage_is_left() {
    let (mut source, port) = listening(DirtSourceConfig {
        pause_after: Duration::from_millis(400),
        idle_timeout: Duration::from_secs(2),
        ..DirtSourceConfig::default()
    });
    let green = |frames: &[TelemetryFrame]| {
        frames
            .iter()
            .filter(|f| f.session.phase == GamePhase::Green)
            .count()
    };
    let game = Game::stage(port, FakeDirtStage::default(), 0.0);
    connect_within(&mut source, Duration::from_secs(10)).expect("the game is heard");
    poll_until(&mut source, Duration::from_secs(10), |f| green(f) >= 10).unwrap();

    // The game is paused: it sends nothing. The pause is said, once.
    game.sending.store(false, Ordering::Relaxed);
    let frames = poll_until(&mut source, Duration::from_secs(10), |f| {
        f.last()
            .is_some_and(|f| f.session.phase == GamePhase::Paused)
    })
    .unwrap();
    let paused = frames.last().unwrap();
    assert_eq!(
        paused.session.track_name, "4.94 km",
        "the last packet, again"
    );
    let until = Instant::now() + Duration::from_millis(600);
    while Instant::now() < until {
        assert!(source.poll().unwrap().is_none(), "the pause is said once");
        std::thread::sleep(source.poll_interval());
    }

    // It goes on: live again, the same connection.
    game.sending.store(true, Ordering::Relaxed);
    let frames = poll_until(&mut source, Duration::from_secs(10), |f| green(f) >= 5).unwrap();
    assert!(
        frames.last().unwrap().seq > paused.seq,
        "the same connection"
    );

    // It is closed: after a while the stage is taken for left, and the port given back.
    game.sending.store(false, Ordering::Relaxed);
    let left = Instant::now();
    let err = poll_until(&mut source, Duration::from_secs(20), |_| false).unwrap_err();
    assert!(
        matches!(&err, SourceError::NotAvailable(why) if why.contains("n'envoie plus rien")),
        "{err}"
    );
    assert!(left.elapsed() >= Duration::from_millis(1900));
    assert!(matches!(source.poll(), Err(SourceError::NotAvailable(_))));
    // Looked for again, and found again when it comes back.
    assert!(source.connect().is_err());
    game.sending.store(true, Ordering::Relaxed);
    connect_within(&mut source, Duration::from_secs(10)).expect("heard again");
}

#[test]
fn what_is_not_a_packet_of_a_stage_is_not_read() {
    // Another program talking on the port: never connected, whatever it sends.
    for (payload, said) in [
        (vec![0xffu8; 264], "illisible"),
        (b"hello".to_vec(), "pas un paquet"),
        (vec![7u8; 1500], "pas un paquet"),
        // The game with another `extradata`: said, with what to change.
        (
            FakeDirtStage::default().at(30.0).to_bytes()[..256].to_vec(),
            "extradata=\"3\"",
        ),
        // The game with no stage loaded.
        (Packet::default().to_bytes(), "pas d'épreuve en cours"),
    ] {
        let (mut source, port) = listening(DirtSourceConfig::default());
        let bytes = payload.clone();
        let _game = Game::start(port, move |_| bytes.clone());
        // Something is waiting: the source takes the time to look, and says why not.
        let deadline = Instant::now() + Duration::from_secs(10);
        let why = loop {
            std::thread::sleep(Duration::from_millis(60));
            match source.connect() {
                Err(SourceError::NotAvailable(why)) if why.contains(said) => break why,
                Err(other) => assert!(Instant::now() < deadline, "{said}: {other}"),
                Ok(()) => panic!("{said}: connected to {} bytes", payload.len()),
            }
        };
        assert!(why.starts_with("DiRT Rally 2.0 : "), "{why}");
        assert!(matches!(source.poll(), Err(SourceError::NotAvailable(_))));
    }
}

#[test]
fn a_port_already_taken_is_said() {
    let taken = UdpSocket::bind("127.0.0.1:0").unwrap();
    let port = taken.local_addr().unwrap().port();
    let mut source = DirtSource::with_config(DirtSourceConfig {
        port,
        ..DirtSourceConfig::default()
    });
    let err = source.connect().unwrap_err();
    assert!(
        matches!(&err, SourceError::NotAvailable(why)
            if why.contains(&format!("le port {port} de ce PC est déjà pris"))),
        "{err}"
    );
    // Freed: the next look takes it.
    drop(taken);
    let err = source.connect().unwrap_err();
    assert!(
        matches!(&err, SourceError::NotAvailable(why) if why.contains("n'envoie rien")),
        "{err}"
    );
    assert_eq!(source.local_addr().unwrap().port(), port);
}

#[test]
fn a_copy_of_the_packets_is_kept_and_bounded() {
    let dir = temp_dir("capture");
    let (mut source, port) = listening(DirtSourceConfig {
        capture_dir: Some(dir.clone()),
        ..DirtSourceConfig::default()
    });
    // Nothing is written before the game is heard.
    assert!(!dir.exists());
    let game = Game::stage(port, FakeDirtStage::default(), 26.0);
    let heard = Instant::now();
    connect_within(&mut source, Duration::from_secs(10)).expect("the game is heard");
    poll_until(&mut source, Duration::from_secs(10), |f| f.len() >= 60).unwrap();
    drop(game);
    source.disconnect();
    let most = heard.elapsed().as_millis() as usize / 50 + 2;

    let files = capture::files(&dir);
    assert_eq!(files.len(), 1, "{files:?}");
    let bytes = std::fs::read(&files[0]).unwrap();
    let records = capture::read(&bytes);
    // 60 frames are at least 0.6 s: a packet every 50 ms at most is kept.
    assert!(
        (5..=most).contains(&records.len()),
        "{} records",
        records.len()
    );
    for pair in records.windows(2) {
        assert!(
            pair[1].0 >= pair[0].0 + 45,
            "{} then {} ms",
            pair[0].0,
            pair[1].0
        );
    }
    for (_, datagram) in &records {
        let p = Packet::parse(datagram).expect("a packet of the game");
        assert_eq!(p.track_length_m, 4937.0);
    }

    // Only the last files are kept.
    for stamp in 1..=5 {
        std::fs::write(dir.join(format!("packets-{stamp}.bin")), b"").unwrap();
    }
    std::fs::write(dir.join("autre.txt"), b"").unwrap();
    let again = capture::Capture::open(&dir).expect("writable");
    drop(again);
    let names: Vec<String> = capture::files(&dir)
        .iter()
        .map(|p| p.file_name().unwrap().to_string_lossy().into_owned())
        .collect();
    assert_eq!(names.len(), capture::KEEP_FILES, "{names:?}");
    assert!(!names.contains(&"packets-1.bin".to_string()), "{names:?}");
    assert!(
        dir.join("autre.txt").exists(),
        "only its own files are removed"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_broken_capture_is_read_as_far_as_it_goes() {
    let p = FakeDirtStage::default().at(30.0).to_bytes();
    let mut bytes = Vec::new();
    for ms in [0u32, 50, 100] {
        bytes.extend(ms.to_le_bytes());
        bytes.extend((p.len() as u16).to_le_bytes());
        bytes.extend(&p);
    }
    assert_eq!(capture::read(&bytes).len(), 3);
    assert_eq!(capture::read(&bytes[..bytes.len() - 1]).len(), 2);
    assert_eq!(capture::read(&bytes[..7]).len(), 0);
    assert_eq!(capture::read(&[]).len(), 0);
}
