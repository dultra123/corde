//! [`DirtSource`] — the `corde_core::TelemetrySource` implementation for DiRT Rally 2.0.
//!
//! The game sends its packets to `127.0.0.1` on the port written in its configuration
//! file; the source listens there. What it does, and does not:
//!
//! * the socket is bound to **`127.0.0.1` only**: nothing outside this machine can reach
//!   it. It is **only read**: the source never sends anything, to the game or to anyone;
//! * a datagram is taken only when it has the size of a packet and the numbers of a car
//!   ([`Packet::parse`]); the rest is dropped (and, when it has the size of what the game
//!   sends with another `extradata`, said in the reason why the game is not read);
//! * `connect` succeeds when the game **is sending now**: datagrams were waiting, and a
//!   new one of a loaded stage comes within [`DirtSourceConfig::connect_wait`]. When
//!   nothing was waiting it answers at once. The socket stays open between two looks —
//!   that is how the game is heard at all;
//! * `poll` converts the newest packet received, at most [`NATIVE_RATE_HZ`] times a
//!   second. The game sends nothing while it is paused: after
//!   [`DirtSourceConfig::pause_after`] of silence the last packet is shown once more as
//!   a pause; after [`DirtSourceConfig::idle_timeout`] the stage is taken for left.
//! * with [`DirtSourceConfig::capture_dir`], a copy of the packets is kept there
//!   ([`crate::capture`]).

use crate::capture::Capture;
use crate::convert::DirtConverter;
use crate::packet::{Packet, PacketError, PACKET_SIZE};
use corde_core::{SourceError, SourceInfo, TelemetrySource};
use corde_protocol::{GameId, TelemetryFrame};
use std::io::ErrorKind;
use std::net::{Ipv4Addr, SocketAddr, UdpSocket};
use std::path::PathBuf;
use std::time::{Duration, Instant};

/// The port Corde listens on unless told otherwise. Not the game's own default (20777):
/// that one is usually taken by the software of the wheel or of a motion rig, and a port
/// has one listener.
pub const DEFAULT_PORT: u16 = 20780;
/// Rate of the frames Corde makes from the game (Hz).
pub const NATIVE_RATE_HZ: f32 = 100.0;
/// Identifier put in `TelemetryFrame::source`.
pub const SOURCE_ID: &str = "dirt-udp";
const LABEL: &str = "DiRT Rally 2.0";
/// Datagrams read in one go at most: the caller is never kept by a flood.
const DRAIN_MAX: usize = 4096;

#[derive(Debug, Clone)]
pub struct DirtSourceConfig {
    /// UDP port on `127.0.0.1` (0: any free port — tests).
    pub port: u16,
    /// How long `connect` waits for a new packet once some were found waiting.
    /// Default 150 ms.
    pub connect_wait: Duration,
    /// Silence after which the game is shown paused. Default 0.5 s.
    pub pause_after: Duration,
    /// Silence after which the stage is taken for left. Default 60 s: a stage restarted
    /// meanwhile stays the same session, and its runs compare as laps.
    pub idle_timeout: Duration,
    /// Where a copy of the packets is kept. Default: nowhere.
    pub capture_dir: Option<PathBuf>,
}

impl Default for DirtSourceConfig {
    fn default() -> Self {
        Self {
            port: DEFAULT_PORT,
            connect_wait: Duration::from_millis(150),
            pause_after: Duration::from_millis(500),
            idle_timeout: Duration::from_secs(60),
            capture_dir: None,
        }
    }
}

/// What came out of emptying the socket.
#[derive(Debug, Default)]
struct Drained {
    /// Datagrams read, whatever they were.
    datagrams: usize,
    /// The newest packet of a loaded stage.
    newest: Option<Packet>,
    /// Why the newest datagram that was not a packet was refused.
    refused: Option<PacketError>,
    /// Packets of the game with no stage loaded.
    blank: usize,
}

pub struct DirtSource {
    cfg: DirtSourceConfig,
    socket: Option<UdpSocket>,
    conv: DirtConverter,
    origin: Instant,
    capture: Option<Capture>,
    /// The last packet converted, and when it came.
    last: Option<(Packet, Instant)>,
    last_frame: Option<Instant>,
    /// The pause was already shown for this silence.
    paused: bool,
    connected: bool,
}

impl DirtSource {
    pub fn new() -> Self {
        Self::with_config(DirtSourceConfig::default())
    }

    pub fn with_config(cfg: DirtSourceConfig) -> Self {
        Self {
            cfg,
            socket: None,
            conv: DirtConverter::new(),
            origin: Instant::now(),
            capture: None,
            last: None,
            last_frame: None,
            paused: false,
            connected: false,
        }
    }

    /// Where the source listens, once it does.
    pub fn local_addr(&self) -> Option<SocketAddr> {
        self.socket.as_ref().and_then(|s| s.local_addr().ok())
    }

    /// Opens the socket if it is not: this machine only, never blocking.
    fn listen(&mut self) -> Result<(), SourceError> {
        if self.socket.is_some() {
            return Ok(());
        }
        let port = self.cfg.port;
        let socket = UdpSocket::bind((Ipv4Addr::LOCALHOST, port)).map_err(|e| {
            SourceError::NotAvailable(if e.kind() == ErrorKind::AddrInUse {
                format!("{LABEL} : le port {port} de ce PC est déjà pris par un autre programme")
            } else {
                format!("{LABEL} : écoute impossible sur le port {port} de ce PC ({e})")
            })
        })?;
        socket
            .set_nonblocking(true)
            .map_err(|e| SourceError::NotAvailable(format!("{LABEL} : {e}")))?;
        self.socket = Some(socket);
        Ok(())
    }

    /// Reads everything that is waiting.
    fn drain(&mut self) -> Drained {
        let mut out = Drained::default();
        let Some(socket) = self.socket.as_ref() else {
            return out;
        };
        // Longer than a packet: a longer datagram is seen as longer, not cut to size.
        let mut buf = [0u8; 2048];
        let mut errors = 0;
        for _ in 0..DRAIN_MAX {
            let size = match socket.recv_from(&mut buf) {
                Ok((size, _)) => size,
                // Nothing more is waiting.
                Err(e) if e.kind() == ErrorKind::WouldBlock => break,
                // One datagram could not be read (on Windows: longer than the buffer, or the
                // report that a datagram sent from this socket was refused — the source
                // sends none). It is gone; the reading goes on, but not forever.
                Err(_) => {
                    errors += 1;
                    if errors > 8 {
                        break;
                    }
                    continue;
                }
            };
            out.datagrams += 1;
            let datagram = &buf[..size];
            match Packet::parse(datagram) {
                Ok(p) => {
                    if let Some(c) = self.capture.as_mut() {
                        c.push(datagram);
                    }
                    if p.is_blank() {
                        out.blank += 1;
                    } else {
                        out.newest = Some(p);
                    }
                }
                Err(e) => out.refused = Some(e),
            }
        }
        out
    }

    fn lost(&mut self, why: impl Into<String>) -> SourceError {
        self.connected = false;
        self.last = None;
        if let Some(mut c) = self.capture.take() {
            c.flush();
        }
        SourceError::NotAvailable(why.into())
    }

    fn silent(found: &Drained) -> String {
        match &found.refused {
            Some(e) => format!("{LABEL} : {e}"),
            None if found.blank > 0 => {
                format!("{LABEL} : pas d'épreuve en cours (le jeu est dans ses menus)")
            }
            None => format!(
                "{LABEL} : le jeu n'envoie rien (fermé, en pause, dans ses menus, ou sa \
                 télémétrie n'est pas activée vers ce port)"
            ),
        }
    }
}

impl Default for DirtSource {
    fn default() -> Self {
        Self::new()
    }
}

impl TelemetrySource for DirtSource {
    fn info(&self) -> SourceInfo {
        SourceInfo {
            game: GameId::DirtRally2,
            id: SOURCE_ID,
            label: LABEL.into(),
            native_rate_hz: NATIVE_RATE_HZ,
        }
    }

    fn connect(&mut self) -> Result<(), SourceError> {
        self.connected = false;
        self.listen()?;
        // What waited since the last look is old: it only says that something talks.
        let waiting = self.drain();
        if waiting.datagrams == 0 {
            return Err(SourceError::NotAvailable(Self::silent(&waiting)));
        }
        let deadline = Instant::now() + self.cfg.connect_wait;
        let mut seen = waiting;
        let first = loop {
            std::thread::sleep(Duration::from_millis(5));
            let found = self.drain();
            if let Some(p) = found.newest {
                break p;
            }
            if found.datagrams > 0 {
                seen = found;
            }
            if Instant::now() >= deadline {
                return Err(SourceError::NotAvailable(Self::silent(&seen)));
            }
        };
        let now = Instant::now();
        tracing::info!(
            "{LABEL} : paquets de {PACKET_SIZE} octets reçus sur 127.0.0.1:{}",
            self.local_addr().map_or(self.cfg.port, |a| a.port())
        );
        self.capture = self.cfg.capture_dir.as_deref().and_then(Capture::open);
        if let Some(c) = self.capture.as_mut() {
            c.push(&first.to_bytes());
        }
        self.conv = DirtConverter::new();
        self.origin = now;
        self.last = Some((first, now));
        self.last_frame = None;
        self.paused = false;
        self.connected = true;
        Ok(())
    }

    fn poll(&mut self) -> Result<Option<TelemetryFrame>, SourceError> {
        if !self.connected || self.socket.is_none() {
            return Err(SourceError::NotAvailable("non connecté".into()));
        }
        let now = Instant::now();
        let min_gap = Duration::from_secs_f32(1.0 / NATIVE_RATE_HZ);
        if self
            .last_frame
            .is_some_and(|t| now.duration_since(t) < min_gap)
        {
            return Ok(None);
        }
        let found = self.drain();
        // The first packet, taken by `connect`, is the first frame.
        let fresh = found.newest.or_else(|| {
            self.last_frame
                .is_none()
                .then(|| self.last.map(|(p, _)| p))
                .flatten()
        });
        if let Some(p) = fresh {
            self.last = Some((p, now));
            self.last_frame = Some(now);
            self.paused = false;
            return Ok(Some(self.conv.frame(
                &p,
                now.duration_since(self.origin),
                true,
                SOURCE_ID,
            )));
        }
        let Some((p, at)) = self.last else {
            return Err(self.lost("non connecté"));
        };
        let silence = now.duration_since(at);
        if silence > self.cfg.idle_timeout {
            return Err(self.lost(format!(
                "{LABEL} : le jeu n'envoie plus rien depuis un moment (épreuve quittée, ou \
                 jeu fermé)"
            )));
        }
        if silence > self.cfg.pause_after && !self.paused {
            self.paused = true;
            self.last_frame = Some(now);
            if let Some(c) = self.capture.as_mut() {
                c.flush();
            }
            return Ok(Some(self.conv.frame(
                &p,
                now.duration_since(self.origin),
                false,
                SOURCE_ID,
            )));
        }
        Ok(None)
    }

    fn poll_interval(&self) -> Duration {
        Duration::from_millis(4)
    }

    fn disconnect(&mut self) {
        self.connected = false;
        self.last = None;
        if let Some(mut c) = self.capture.take() {
            c.flush();
        }
        self.socket = None;
    }
}
