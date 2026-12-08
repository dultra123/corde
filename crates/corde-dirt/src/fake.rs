//! Plausible packets of DiRT Rally 2.0, for the tests and the development tools: a car
//! that waits on the start line, drives the stage at a constant speed, rolls on after the
//! finish, stands, and is put back on the start line — again and again.
//!
//! Nobody could tell for sure how the game says a stage is finished: [`Finish`] chooses
//! one of the ways it may, so that each is tried.

use crate::packet::Packet;

/// How the fake game says that the stage is finished.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Finish {
    /// It publishes the time of the stage, and its clock goes on.
    Publishes,
    /// Its clock stops on the finish line while the car rolls on.
    #[default]
    ClockStops,
    /// Its clock goes back to zero on the finish line.
    ClockResets,
    /// Nothing: the clock and the distance go on past the length of the stage.
    Nothing,
}

/// A stage driven again and again.
#[derive(Debug, Clone)]
pub struct FakeDirtStage {
    /// Length of the stage, metres.
    pub length_m: f32,
    /// Rev limit of the car.
    pub max_rpm: f32,
    /// Seconds on the start line before each run.
    pub wait_s: f64,
    /// Time of the first run; the next two are a quarter and half a second slower, then
    /// again.
    pub run_s: f64,
    /// Seconds rolling after the finish line (at least one), then standing.
    pub roll_s: f64,
    pub stand_s: f64,
    pub finish: Finish,
    /// What the distance of the game reads on the start line.
    pub start_m: f32,
    /// The very first run is restarted after this many seconds: back on the start line,
    /// and everything goes on from there as on a stage just loaded.
    pub gives_up_after_s: Option<f64>,
}

impl Default for FakeDirtStage {
    fn default() -> Self {
        Self {
            length_m: 4937.0,
            max_rpm: 7800.0,
            wait_s: 6.0,
            run_s: 95.0,
            roll_s: 4.0,
            stand_s: 5.0,
            finish: Finish::default(),
            start_m: 0.0,
            gives_up_after_s: None,
        }
    }
}

impl FakeDirtStage {
    /// One wait, one run, the roll and the stand.
    pub fn cycle_s(&self) -> f64 {
        self.wait_s + self.run_s + self.roll_s + self.stand_s
    }

    /// The time of run `k` (0 first).
    pub fn run_time_s(&self, k: u64) -> f64 {
        self.run_s + 0.25 * (k % 3) as f64
    }

    /// The packet the game sends `t` seconds after the stage was loaded.
    pub fn at(&self, t: f64) -> Packet {
        let run_time_s = t as f32;
        let t = match self.gives_up_after_s {
            Some(after) if t >= self.wait_s + after => t - self.wait_s - after,
            _ => t,
        };
        let cycle = self.cycle_s();
        let k = (t / cycle).floor().max(0.0) as u64;
        let into = t - k as f64 * cycle;
        let run = self.run_time_s(k);
        let speed = self.length_m / run as f32;
        // Since the start line: seconds driven, and what the clock shows.
        let (driven, clock, moving) = if into < self.wait_s {
            (0.0, 0.0, false)
        } else if into < self.wait_s + run {
            let d = into - self.wait_s;
            (d, d, true)
        } else {
            // After the finish: rolling at a third of the speed, then standing.
            let after = into - self.wait_s - run;
            let rolling = after.min(self.roll_s - (run - self.run_s));
            let moving = after < self.roll_s - (run - self.run_s);
            let clock = match self.finish {
                Finish::Publishes | Finish::Nothing => run + after,
                Finish::ClockStops => run,
                Finish::ClockResets => 0.0,
            };
            (run + rolling / 3.0, clock, moving)
        };
        let dist = self.start_m + speed * driven as f32;
        let finished_runs = k + u64::from(into >= self.wait_s + run);
        let last_time = match (self.finish, finished_runs) {
            (Finish::Publishes, n) if n > 0 => self.run_time_s(n - 1) as f32,
            _ => 0.0,
        };
        let v = if !moving {
            0.0
        } else if driven > run {
            speed / 3.0
        } else {
            speed
        };
        Packet {
            run_time_s,
            stage_time_s: clock as f32,
            stage_distance_m: dist,
            total_distance_m: dist,
            pos: [dist * 0.6, 240.0, dist * 0.8],
            speed_ms: v,
            vel: [v * 0.6, 0.0, v * 0.8],
            roll: [0.8, 0.0, -0.6],
            pitch: [0.6, 0.0, 0.8],
            susp_mm: [10.0, 11.0, 12.0, 13.0],
            wheel_speed_ms: [v; 4],
            throttle: if moving && driven <= run { 0.85 } else { 0.0 },
            steering: 0.1,
            brake: if moving && driven > run { 0.4 } else { 0.0 },
            gear: if moving { 4.0 } else { 1.0 },
            g_lat: 0.3,
            g_long: 0.1,
            rpm: if moving { 6200.0 } else { 950.0 },
            race_position: 1.0,
            brake_temp_c: [210.0, 215.0, 320.0, 318.0],
            tyre_pressure_psi: [26.0, 26.5, 27.0, 27.5],
            track_length_m: self.length_m,
            last_time_s: last_time,
            max_rpm: self.max_rpm,
            idle_rpm: 900.0,
            max_gears: 6.0,
            ..Packet::default()
        }
    }
}
