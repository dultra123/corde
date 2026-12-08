//! Packets of the game → frames of Corde.
//!
//! A stage has no laps: as for the other rally game (ADR 0020 § H), **each run of a stage
//! is a lap**. It starts when the clock of the stage leaves zero and ends at the finish;
//! the wait on the start line and what follows the finish are shown « in the pits ».
//!
//! The finish is the part nobody could tell for sure without the game: every way the
//! game may say it is listened to, the most official first —
//!
//! 1. the game publishes the time of the stage (`last_time_s` changes): that time;
//! 2. the clock stops while the car rolls on: the time on the clock;
//! 3. the clock goes back to zero (or starts again) with the car at the end of the
//!    stage: the last time the clock showed;
//! 4. the car is past the length of the stage and none of the above came within two
//!    seconds: the time on the clock when the length was reached.
//!
//! A clock that goes back to zero anywhere else is a run given up: a lap without a time.
//! Laps of a rallycross race are read the same way (the game publishes each lap's time).
//!
//! `TODO(verify-in-game)`: which of the four the game really does; where the distance
//! reads zero; the wheels' order; the fields marked unsure in `packet.rs`.

use crate::packet::{Packet, FRONT_LEFT, FRONT_RIGHT, REAR_LEFT, REAR_RIGHT};
use corde_protocol::{
    Control, GameId, GamePhase, PlayerTelemetry, SessionType, Standing, TelemetryFrame,
    PROTOCOL_VERSION,
};
use std::time::Duration;

/// How far the car must roll with the clock stopped for it to be the finish.
const FINISH_ROLL_M: f32 = 2.0;
/// How close to the length of the stage a clock that starts again means « finished ».
const END_ZONE_M: f32 = 30.0;
/// How long the more official signs of the finish are waited for once the length of the
/// stage is reached.
const LENGTH_WAIT_S: f32 = 2.0;
/// Below this a length is not one (the game before a stage is loaded).
const MIN_LENGTH_M: f32 = 100.0;
/// A clock below this reads zero.
const ZERO_S: f32 = 0.0005;
const PSI_TO_KPA: f32 = 6.894_757;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
enum Run {
    /// On the start line, after the finish, or a stage joined on the way.
    #[default]
    Out,
    Running,
}

/// What is kept of the packet before.
#[derive(Debug, Clone, Copy)]
struct Seen {
    clock: f32,
    last_time: f32,
}

/// Keeps what has to be remembered from one packet to the next. One per connection to the
/// game.
#[derive(Debug, Default)]
pub struct DirtConverter {
    seq: u64,
    /// When the first packet came, on the caller's clock.
    origin: Option<Duration>,
    /// What the runs belong to (the length of the stage, in decimetres): they are
    /// forgotten when it changes.
    stage: Option<i64>,
    run: Run,
    /// The clock was seen at zero: a run may start.
    armed: bool,
    /// Runs started and runs given up so far.
    boundaries: i32,
    finished: i32,
    last_s: Option<f32>,
    best_s: Option<f32>,
    /// Distance in the stage on the start line.
    start_m: f32,
    seen: Option<Seen>,
    /// Where the car was when the clock stopped moving.
    frozen_at_m: Option<f32>,
    /// The length of the stage was reached: the time then, and the clock then.
    reached: Option<(f32, f32)>,
    /// The finish: the time of the run. Counted on the next packet.
    crossed: Option<f32>,
}

impl DirtConverter {
    pub fn new() -> Self {
        Self::default()
    }

    /// The name given to a stage: nothing in a packet names it, its length tells it from
    /// another.
    pub fn stage_name(length_m: f32) -> String {
        if length_m >= MIN_LENGTH_M {
            format!("{:.2} km", length_m / 1000.0)
        } else {
            String::new()
        }
    }

    /// The name given to a car: nothing names it either; its rev limit tells most cars
    /// apart.
    pub fn car_name(max_rpm: f32) -> String {
        if max_rpm >= 1000.0 {
            format!("{:.0} rpm", max_rpm)
        } else {
            String::new()
        }
    }

    /// One frame from one packet. `now` is a monotonic clock (any origin). `live` is false
    /// for a packet shown again because the game stopped sending (a pause).
    pub fn frame(
        &mut self,
        p: &Packet,
        now: Duration,
        live: bool,
        source_id: &str,
    ) -> TelemetryFrame {
        let origin = *self.origin.get_or_insert(now);
        let elapsed = now.saturating_sub(origin).as_secs_f64();

        let length = if p.track_length_m >= MIN_LENGTH_M {
            p.track_length_m
        } else {
            0.0
        };
        let stage = (f64::from(length) * 10.0).round() as i64;
        if self.stage != Some(stage) {
            // Another stage: other runs. The session clock and the counter go on.
            *self = Self {
                seq: self.seq,
                origin: self.origin,
                stage: Some(stage),
                ..Self::default()
            };
        }

        let clock = p.stage_time_s.max(0.0);
        let dist = p.stage_distance_m;
        // The frame on which the finish is counted still belongs to the run, so that the
        // lap tracker sees the end before the count moves.
        let mut finished_now = false;
        if let Some(time) = self.crossed.take() {
            self.finished += 1;
            self.last_s = Some(time);
            self.best_s = Some(self.best_s.map_or(time, |b| b.min(time)));
            self.run = Run::Out;
            self.armed = false;
            self.frozen_at_m = None;
            self.reached = None;
            finished_now = true;
            // A lap that follows a lap (rallycross): the clock is already running again.
            if live && clock > ZERO_S && clock + ZERO_S < time {
                self.begin();
                self.start_m = dist;
            }
        }
        if live && !finished_now {
            let before = self.seen;
            let along = dist - self.start_m;
            // Where the game says the car is in the stage: its own distance when it
            // reads zero on the start line, else the distance since that line.
            let place = if self.start_m.abs() < 50.0 {
                dist
            } else {
                along
            };
            let at_the_end = length > 0.0 && place >= length - END_ZONE_M;
            let published = before.is_some_and(|b| {
                p.last_time_s > ZERO_S && (p.last_time_s - b.last_time).abs() > ZERO_S
            });
            if self.run == Run::Running && published {
                // 1. The game gives the time itself.
                self.crossed = Some(p.last_time_s);
            } else if clock <= ZERO_S {
                if self.run == Run::Running {
                    match before {
                        // 3. Back to zero at the end of the stage: the finish.
                        Some(b) if at_the_end && b.clock > ZERO_S => self.crossed = Some(b.clock),
                        // Anywhere else: the run was given up, it ends here.
                        _ => {
                            self.boundaries += 1;
                            self.run = Run::Out;
                        }
                    }
                }
                if self.crossed.is_none() {
                    self.run = Run::Out;
                    self.armed = true;
                    self.start_m = dist;
                    self.frozen_at_m = None;
                    self.reached = None;
                }
            } else if self.run == Run::Out {
                // The clock left zero: a run starts.
                if self.armed && before.is_some_and(|b| b.clock <= ZERO_S) {
                    self.begin();
                }
            } else if let Some(b) = before {
                if clock < b.clock - ZERO_S {
                    if at_the_end {
                        // 3. The clock started again at the end of the stage.
                        self.crossed = Some(b.clock);
                    } else {
                        // A restart of which no packet at zero was seen: the run given
                        // up ends here, another starts.
                        self.begin();
                    }
                } else if (clock - b.clock).abs() <= f32::EPSILON {
                    // 2. The clock stopped: the finish, when the car rolls on.
                    let at = *self.frozen_at_m.get_or_insert(dist);
                    if dist - at >= FINISH_ROLL_M {
                        self.crossed = Some(clock);
                    }
                } else {
                    self.frozen_at_m = None;
                    // 4. Past the length of the stage, and nothing more official came.
                    if length > 0.0 && place >= length {
                        let (time, noted) = *self.reached.get_or_insert_with(|| {
                            let over = place - length;
                            let speed = p.speed_ms.abs().max(1.0);
                            ((clock - over / speed).max(0.0), clock)
                        });
                        if clock - noted >= LENGTH_WAIT_S {
                            self.crossed = Some(time);
                        }
                    }
                }
            }
            self.seen = Some(Seen {
                clock,
                last_time: p.last_time_s,
            });
        }

        // --- the frame.
        let running = self.run == Run::Running || finished_now;
        let along = if running {
            (dist - self.start_m).max(0.0)
        } else {
            0.0
        };
        let done = finished_now || self.crossed.is_some() || self.reached.is_some();
        let fraction = match (running, done, length > 0.0) {
            (false, _, _) => 0.0,
            (true, true, _) => 1.0,
            (true, false, true) => (along / length).clamp(0.0, 1.0),
            (true, false, false) => 0.5,
        };
        let current_s = if running { clock } else { 0.0 };
        let (number, completed) = (self.boundaries - 1, self.finished);
        let sector = ((fraction * 3.0) as u8).min(2) + 1;

        self.seq += 1;
        let mut f = TelemetryFrame {
            v: PROTOCOL_VERSION,
            seq: self.seq,
            wall_ms: std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map_or(0, |d| d.as_millis() as u64),
            source: source_id.to_string(),
            ..TelemetryFrame::default()
        };
        let s = &mut f.session;
        s.game = GameId::DirtRally2;
        s.track_name = Self::stage_name(length);
        s.track_length_m = length;
        s.session_type = SessionType::Practice;
        s.phase = if live {
            GamePhase::Green
        } else {
            GamePhase::Paused
        };
        s.elapsed_s = elapsed;
        s.num_vehicles = 1;
        s.in_realtime = true;

        let mut player = PlayerTelemetry {
            vehicle_model: Self::car_name(p.max_rpm),
            place: 1,
            in_pits: !running,
            ..PlayerTelemetry::default()
        };
        player.vehicle_name = player.vehicle_model.clone();
        let lap = &mut player.lap;
        lap.lap_number = number;
        lap.laps_completed = completed;
        lap.lap_start_s = elapsed - f64::from(current_s);
        lap.current_lap_s = current_s;
        lap.time_into_lap_s = current_s;
        lap.current_sector = sector;
        lap.last_lap_s = self.last_s;
        lap.best_lap_s = self.best_s;
        lap.lap_dist_m = along;
        lap.lap_fraction = fraction;
        // The game times the runs: a run given up is never timed by Corde's stopwatch.
        lap.count_lap_flag = Some(if running { 2 } else { 0 });

        let m = &mut player.motion;
        m.pos = [
            f64::from(p.pos[0]),
            f64::from(p.pos[1]),
            f64::from(p.pos[2]),
        ];
        m.speed_ms = p.speed_ms;
        m.speed_kmh = p.speed_ms * 3.6;
        m.g_lat = p.g_lat;
        m.g_long = p.g_long;
        // The back-to-front axis of the car, seen from above.
        m.heading_rad = p.pitch[0].atan2(p.pitch[2]);

        let e = &mut player.engine;
        e.rpm = p.rpm;
        e.max_rpm = p.max_rpm;
        e.gear = p.gear();
        e.max_gears = if (1.0..=9.0).contains(&p.max_gears) {
            p.max_gears as u8
        } else {
            0
        };

        let i = &mut player.inputs;
        i.throttle = p.throttle.clamp(0.0, 1.0);
        i.brake = p.brake.clamp(0.0, 1.0);
        i.clutch = p.clutch.clamp(0.0, 1.0);
        i.steering = p.steering.clamp(-1.0, 1.0);
        i.throttle_raw = i.throttle;
        i.brake_raw = i.brake;
        i.clutch_raw = i.clutch;
        i.steering_raw = i.steering;

        // Front left, front right, rear left, rear right.
        for (wheel, theirs) in [FRONT_LEFT, FRONT_RIGHT, REAR_LEFT, REAR_RIGHT]
            .into_iter()
            .enumerate()
        {
            let w = &mut player.wheels[wheel];
            w.brake_temp_c = p.brake_temp_c[theirs];
            w.susp_deflection_m = p.susp_mm[theirs] / 1000.0;
            let psi = p.tyre_pressure_psi[theirs];
            w.pressure_kpa = if (1.0..=100.0).contains(&psi) {
                psi * PSI_TO_KPA
            } else {
                0.0
            };
            w.wear_remaining = 1.0;
        }

        // Unsure fields: only kept when they look like what they are said to be.
        if p.fuel > 0.0 && p.fuel <= 500.0 {
            player.energy.fuel_l = p.fuel;
            if p.fuel_capacity >= p.fuel && p.fuel_capacity <= 500.0 {
                player.energy.fuel_capacity_l = p.fuel_capacity;
                player.energy.fuel_fraction = p.fuel / p.fuel_capacity;
            }
        }

        f.standings = vec![Standing {
            is_player: true,
            control: Control::LocalPlayer,
            place: 1,
            class_place: 1,
            laps_completed: completed,
            sector,
            lap_dist_m: along,
            lap_fraction: fraction,
            in_pits: player.in_pits,
            best_lap_s: self.best_s,
            last_lap_s: self.last_s,
            time_into_lap_s: current_s,
            pos: p.pos,
            speed_kmh: p.speed_ms * 3.6,
            vehicle_name: player.vehicle_name.clone(),
            ..Standing::default()
        }];
        f.player = Some(player);
        f
    }

    /// A run starts (the one in progress, if any, was given up).
    fn begin(&mut self) {
        self.boundaries += 1;
        self.run = Run::Running;
        self.armed = false;
        self.frozen_at_m = None;
        self.reached = None;
    }
}
