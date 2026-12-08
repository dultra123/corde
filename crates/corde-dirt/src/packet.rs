//! The telemetry packet of DiRT Rally 2.0, as the game sends it with `extradata="3"`:
//! **66 numbers of 32 bits, little-endian floats, 264 bytes**, one packet per physics
//! step sent (the `delay` of the game's configuration file).
//!
//! The layout is the one the publisher's racing games have shared for years. It is
//! not documented by the publisher; it is rewritten here from what three independent
//! readers agree on. The fields marked *unsure* are taken from that older common
//! layout and have not been checked against this game: nothing important rests on
//! them.
//!
//! | # | Field | Unit |
//! |---|---|---|
//! | 0 | time since the session was loaded | s |
//! | 1 | time of the stage (0 before the start) | s |
//! | 2 | distance driven in the stage | m |
//! | 3 | distance driven overall | m |
//! | 4–6 | position x, y (up), z | m |
//! | 7 | speed | m/s |
//! | 8–10 | velocity x, y, z | m/s |
//! | 11–13 | « roll » vector: the car's left-to-right axis | – |
//! | 14–16 | « pitch » vector: the car's back-to-front axis | – |
//! | 17–20 | suspension travel, **rear left, rear right, front left, front right** | mm |
//! | 21–24 | suspension speed, same order | mm/s |
//! | 25–28 | wheel speed, same order | m/s |
//! | 29 | throttle | 0..1 |
//! | 30 | steering | −1..1 |
//! | 31 | brake | 0..1 |
//! | 32 | clutch | 0..1 |
//! | 33 | gear: 0 neutral, 1.. forward; reverse is 10 or below zero | – |
//! | 34 | lateral acceleration | g |
//! | 35 | longitudinal acceleration | g |
//! | 36 | lap (rallycross) | – |
//! | 37 | engine speed | **rpm ÷ 10** |
//! | 39 | position in the race | – |
//! | 43, 44 | traction control, anti-lock brakes (*unsure*) | – |
//! | 45, 46 | fuel in the tank, its capacity (*unsure*) | – |
//! | 47 | in the pits (*unsure*) | – |
//! | 48–50 | sector, times of sectors 1 and 2 (*unsure*) | –, s |
//! | 51–54 | brake temperature, rear left, rear right, front left, front right | °C |
//! | 55–58 | tyre pressure, same order (*unsure*) | psi |
//! | 59 | laps done (*unsure*) | – |
//! | 60 | laps of the race | – |
//! | 61 | length of the stage or of the lap | m |
//! | 62 | time of the last lap or stage | s |
//! | 63 | highest engine speed | rpm ÷ 10 |
//! | 64 | idle engine speed (*unsure*) | rpm ÷ 10 |
//! | 65 | number of gears (*unsure*) | – |
//!
//! Nothing in a packet names the car, the stage or the driver.

/// Numbers in a packet.
pub const FIELDS: usize = 66;
/// Bytes of a packet.
pub const PACKET_SIZE: usize = FIELDS * 4;
/// Sizes of the packets the game sends with another `extradata` (0, 1 and 2): told apart
/// to say what to change in the game's configuration file.
pub const SHORTER_SIZES: [usize; 3] = [17 * 4, 38 * 4, 64 * 4];

/// One wheel of a group of four in the game's order.
pub const REAR_LEFT: usize = 0;
pub const REAR_RIGHT: usize = 1;
pub const FRONT_LEFT: usize = 2;
pub const FRONT_RIGHT: usize = 3;

#[derive(Debug, Clone, PartialEq, thiserror::Error)]
pub enum PacketError {
    /// The game sends less than everything: `extradata` is not 3.
    #[error("paquet de {0} octets : le jeu n'envoie pas tout (il faut extradata=\"3\" dans son fichier de configuration)")]
    Short(usize),
    #[error(
        "paquet de {0} octets : ce n'est pas un paquet de DiRT Rally 2.0 ({PACKET_SIZE} attendus)"
    )]
    Size(usize),
    /// Numbers that no car produces: another program is talking on this port.
    #[error("paquet illisible : ce n'est pas la télémétrie du jeu")]
    Garbage,
}

/// One packet, its numbers by name. Every number is finite.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Packet {
    pub run_time_s: f32,
    pub stage_time_s: f32,
    pub stage_distance_m: f32,
    pub total_distance_m: f32,
    pub pos: [f32; 3],
    pub speed_ms: f32,
    pub vel: [f32; 3],
    /// The car's left-to-right axis.
    pub roll: [f32; 3],
    /// The car's back-to-front axis.
    pub pitch: [f32; 3],
    /// Rear left, rear right, front left, front right — as the next three.
    pub susp_mm: [f32; 4],
    pub susp_speed: [f32; 4],
    pub wheel_speed_ms: [f32; 4],
    pub throttle: f32,
    pub steering: f32,
    pub brake: f32,
    pub clutch: f32,
    pub gear: f32,
    pub g_lat: f32,
    pub g_long: f32,
    pub lap: f32,
    /// Already multiplied back: revolutions per minute.
    pub rpm: f32,
    pub race_position: f32,
    pub traction_control: f32,
    pub anti_lock: f32,
    pub fuel: f32,
    pub fuel_capacity: f32,
    pub in_pits: f32,
    pub sector: f32,
    pub sector1_s: f32,
    pub sector2_s: f32,
    pub brake_temp_c: [f32; 4],
    pub tyre_pressure_psi: [f32; 4],
    pub laps_done: f32,
    pub total_laps: f32,
    pub track_length_m: f32,
    pub last_time_s: f32,
    pub max_rpm: f32,
    pub idle_rpm: f32,
    pub max_gears: f32,
}

impl Packet {
    /// Reads a datagram. Refuses another size, and numbers that are not finite or far out
    /// of what a car does (another program on the port).
    pub fn parse(bytes: &[u8]) -> Result<Self, PacketError> {
        if bytes.len() != PACKET_SIZE {
            return Err(if SHORTER_SIZES.contains(&bytes.len()) {
                PacketError::Short(bytes.len())
            } else {
                PacketError::Size(bytes.len())
            });
        }
        let mut v = [0f32; FIELDS];
        for (i, chunk) in bytes.chunks_exact(4).enumerate() {
            let x = f32::from_le_bytes([chunk[0], chunk[1], chunk[2], chunk[3]]);
            if !x.is_finite() {
                return Err(PacketError::Garbage);
            }
            v[i] = x;
        }
        let four = |at: usize| [v[at], v[at + 1], v[at + 2], v[at + 3]];
        let three = |at: usize| [v[at], v[at + 1], v[at + 2]];
        let p = Self {
            run_time_s: v[0],
            stage_time_s: v[1],
            stage_distance_m: v[2],
            total_distance_m: v[3],
            pos: three(4),
            speed_ms: v[7],
            vel: three(8),
            roll: three(11),
            pitch: three(14),
            susp_mm: four(17),
            susp_speed: four(21),
            wheel_speed_ms: four(25),
            throttle: v[29],
            steering: v[30],
            brake: v[31],
            clutch: v[32],
            gear: v[33],
            g_lat: v[34],
            g_long: v[35],
            lap: v[36],
            rpm: v[37] * 10.0,
            race_position: v[39],
            traction_control: v[43],
            anti_lock: v[44],
            fuel: v[45],
            fuel_capacity: v[46],
            in_pits: v[47],
            sector: v[48],
            sector1_s: v[49],
            sector2_s: v[50],
            brake_temp_c: four(51),
            tyre_pressure_psi: four(55),
            laps_done: v[59],
            total_laps: v[60],
            track_length_m: v[61],
            last_time_s: v[62],
            max_rpm: v[63] * 10.0,
            idle_rpm: v[64] * 10.0,
            max_gears: v[65],
        };
        // What no car of the game does. Wide on purpose: this only tells the game from
        // something else.
        let sane = (0.0..=1.0e7).contains(&p.run_time_s)
            && (0.0..=1.0e6).contains(&p.stage_time_s)
            && p.speed_ms.abs() <= 200.0
            && (-0.01..=1.01).contains(&p.throttle)
            && (-0.01..=1.01).contains(&p.brake)
            && (-1.01..=1.01).contains(&p.steering)
            && (-2.0..=12.0).contains(&p.gear)
            && (0.0..=30_000.0).contains(&p.rpm)
            && (0.0..=30_000.0).contains(&p.max_rpm)
            && (0.0..=200_000.0).contains(&p.track_length_m);
        if sane {
            Ok(p)
        } else {
            Err(PacketError::Garbage)
        }
    }

    /// No stage is loaded: no engine, no length. What the game may send from its menus.
    pub fn is_blank(&self) -> bool {
        self.rpm == 0.0 && self.max_rpm == 0.0 && self.track_length_m == 0.0
    }

    /// The gear as Corde shows it: −1 reverse, 0 neutral, 1.. forward.
    pub fn gear(&self) -> i8 {
        let g = self.gear.round();
        if !(0.0..10.0).contains(&g) {
            -1
        } else {
            g as i8
        }
    }

    /// The same packet as bytes (for the fake game and the tests).
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut v = [0f32; FIELDS];
        v[0] = self.run_time_s;
        v[1] = self.stage_time_s;
        v[2] = self.stage_distance_m;
        v[3] = self.total_distance_m;
        v[4..7].copy_from_slice(&self.pos);
        v[7] = self.speed_ms;
        v[8..11].copy_from_slice(&self.vel);
        v[11..14].copy_from_slice(&self.roll);
        v[14..17].copy_from_slice(&self.pitch);
        v[17..21].copy_from_slice(&self.susp_mm);
        v[21..25].copy_from_slice(&self.susp_speed);
        v[25..29].copy_from_slice(&self.wheel_speed_ms);
        v[29] = self.throttle;
        v[30] = self.steering;
        v[31] = self.brake;
        v[32] = self.clutch;
        v[33] = self.gear;
        v[34] = self.g_lat;
        v[35] = self.g_long;
        v[36] = self.lap;
        v[37] = self.rpm / 10.0;
        v[39] = self.race_position;
        v[43] = self.traction_control;
        v[44] = self.anti_lock;
        v[45] = self.fuel;
        v[46] = self.fuel_capacity;
        v[47] = self.in_pits;
        v[48] = self.sector;
        v[49] = self.sector1_s;
        v[50] = self.sector2_s;
        v[51..55].copy_from_slice(&self.brake_temp_c);
        v[55..59].copy_from_slice(&self.tyre_pressure_psi);
        v[59] = self.laps_done;
        v[60] = self.total_laps;
        v[61] = self.track_length_m;
        v[62] = self.last_time_s;
        v[63] = self.max_rpm / 10.0;
        v[64] = self.idle_rpm / 10.0;
        v[65] = self.max_gears;
        v.iter().flat_map(|x| x.to_le_bytes()).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> Packet {
        Packet {
            run_time_s: 42.5,
            stage_time_s: 30.25,
            stage_distance_m: 812.0,
            total_distance_m: 812.0,
            pos: [10.0, 250.0, -40.0],
            speed_ms: 31.0,
            vel: [3.0, 0.1, 30.8],
            roll: [1.0, 0.0, 0.0],
            pitch: [0.0, 0.0, 1.0],
            susp_mm: [10.0, 11.0, 12.0, 13.0],
            wheel_speed_ms: [31.0, 31.1, 30.9, 30.8],
            throttle: 0.8,
            steering: -0.2,
            brake: 0.0,
            gear: 4.0,
            g_lat: 0.6,
            g_long: 0.2,
            rpm: 6200.0,
            brake_temp_c: [210.0, 215.0, 320.0, 318.0],
            track_length_m: 4937.0,
            max_rpm: 7800.0,
            idle_rpm: 900.0,
            max_gears: 6.0,
            ..Packet::default()
        }
    }

    #[test]
    fn a_packet_is_264_bytes_of_66_little_endian_floats() {
        assert_eq!(PACKET_SIZE, 264);
        let p = sample();
        let bytes = p.to_bytes();
        assert_eq!(bytes.len(), 264);
        // Where the readers agree: the engine speed is sent divided by ten.
        let at = |i: usize| f32::from_le_bytes(bytes[i * 4..i * 4 + 4].try_into().unwrap());
        assert_eq!(at(1), 30.25);
        assert_eq!(at(7), 31.0);
        assert_eq!(at(33), 4.0);
        assert_eq!(at(37), 620.0);
        assert_eq!(at(51), 210.0);
        assert_eq!(at(61), 4937.0);
        assert_eq!(at(63), 780.0);
        assert_eq!(Packet::parse(&bytes), Ok(p));
    }

    #[test]
    fn other_sizes_and_other_talkers_are_refused() {
        let bytes = sample().to_bytes();
        assert_eq!(Packet::parse(&bytes[..68]), Err(PacketError::Short(68)));
        assert_eq!(Packet::parse(&bytes[..152]), Err(PacketError::Short(152)));
        assert_eq!(Packet::parse(&bytes[..256]), Err(PacketError::Short(256)));
        assert_eq!(Packet::parse(&bytes[..263]), Err(PacketError::Size(263)));
        assert_eq!(Packet::parse(&[]), Err(PacketError::Size(0)));
        assert_eq!(Packet::parse(&[0u8; 1500]), Err(PacketError::Size(1500)));
        // Not a number, or not a car.
        let mut bad = bytes.clone();
        bad[28..32].copy_from_slice(&f32::NAN.to_le_bytes());
        assert_eq!(Packet::parse(&bad), Err(PacketError::Garbage));
        let mut bad = bytes.clone();
        bad[28..32].copy_from_slice(&f32::INFINITY.to_le_bytes());
        assert_eq!(Packet::parse(&bad), Err(PacketError::Garbage));
        for (field, value) in [(29, 7.0f32), (33, 40.0), (37, 9.0e6), (7, 1.0e4), (0, -5.0)] {
            let mut bad = bytes.clone();
            bad[field * 4..field * 4 + 4].copy_from_slice(&value.to_le_bytes());
            assert_eq!(
                Packet::parse(&bad),
                Err(PacketError::Garbage),
                "field {field}"
            );
        }
        assert_eq!(Packet::parse(&[0xffu8; 264]), Err(PacketError::Garbage));
        // All zeros is a packet (the game before a stage).
        assert!(Packet::parse(&[0u8; 264]).is_ok());
    }

    #[test]
    fn reverse_is_ten_or_below_zero() {
        let gear = |g: f32| {
            Packet {
                gear: g,
                ..Packet::default()
            }
            .gear()
        };
        assert_eq!(gear(0.0), 0);
        assert_eq!(gear(1.0), 1);
        assert_eq!(gear(6.0), 6);
        assert_eq!(gear(10.0), -1);
        assert_eq!(gear(-1.0), -1);
    }
}
