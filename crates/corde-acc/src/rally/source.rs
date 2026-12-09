//! [`RallySource`] — the `corde_core::TelemetrySource` implementation for Assetto Corsa
//! Rally.
//!
//! The game publishes pages of the names of Competizione's: what tells them apart is in
//! the physics page (temperatures in kelvins, see [`super::convert::is_rally`]).
//!
//! * `connect` opens the pages and checks that the physics page is this game's, which
//!   also says that a stage is being driven. A blank physics page (the menus, a pause, a
//!   replay, the stop zone) does not say whose it is: not available, and looked at again
//!   a moment later. `Graphics::status` is not asked: the game leaves it at zero while a
//!   stage is driven (seen in the game, build of November 2026).
//! * Nothing in the pages says that the game was closed, and they outlive it for as long
//!   as another program keeps them open: `connect` only takes pages whose physics counter
//!   moved since it last looked.
//! * The game writes its static page — the name of the stage — a moment after the stage
//!   loaded, and empties it when the stage is left, a few seconds before its pages stop
//!   moving. `connect` waits for the name: a stage without one is no stage. While connected,
//!   an emptied static page changes nothing — the names read before are kept —, so that
//!   leaving a stage does not start a session under no name (seen at the owner's: one
//!   empty « unknown » session after each stage, 1.12.0 to 1.15.1).
//! * `poll` copies the pages; a new frame is made when one of the two step counters moved,
//!   at most [`NATIVE_RATE_HZ`] times a second.
//! * The game left (the pages are gone, or nothing moved for
//!   [`RallySourceConfig::stall_timeout`]) or the stage was (the car has not been
//!   simulated for [`RallySourceConfig::idle_timeout`]): not available, and the mappings
//!   are closed.

use super::convert::{is_blank, is_rally, RallyConverter};
use crate::layout::Static;
use crate::reader::{open_default_reader, PageReader};
use corde_core::{SourceError, SourceInfo, TelemetrySource};
use corde_protocol::{GameId, TelemetryFrame};
use std::path::PathBuf;
use std::time::{Duration, Instant};

/// Rate of the frames Corde makes from the game (Hz).
pub const NATIVE_RATE_HZ: f32 = 100.0;
/// Identifier put in `TelemetryFrame::source`.
pub const SOURCE_ID: &str = "acrally-shm";
const LABEL: &str = "Assetto Corsa Rally";

#[derive(Debug, Clone)]
pub struct RallySourceConfig {
    /// Read three files of this directory instead of the game's mappings (tests,
    /// development).
    pub dir: Option<PathBuf>,
    /// How long nothing may move before the game is taken for gone. Default 5 s (the
    /// counter of the physics page keeps running through a pause).
    pub stall_timeout: Duration,
    /// How long the game may go without simulating the car (its physics page blank: a
    /// pause, the stop zone after the finish, a replay, the menus) before the stage is
    /// taken for left. Default 60 s: a stage restarted meanwhile stays the same session,
    /// and its runs compare as laps.
    pub idle_timeout: Duration,
}

impl Default for RallySourceConfig {
    fn default() -> Self {
        Self {
            dir: None,
            stall_timeout: Duration::from_secs(5),
            idle_timeout: Duration::from_secs(60),
        }
    }
}

pub struct RallySource {
    cfg: RallySourceConfig,
    reader: Option<Box<dyn PageReader>>,
    conv: RallyConverter,
    origin: Instant,
    last_ids: Option<(i32, i32)>,
    last_change: Instant,
    last_frame: Option<Instant>,
    /// The static page of the stage being driven, as last read with its name.
    named: Option<Static>,
    /// Since when the game has not been simulating the car.
    blank_since: Option<Instant>,
    /// The counter of the physics page when it was last looked at, connected or not.
    looked: Option<i32>,
}

impl RallySource {
    pub fn new() -> Self {
        Self::with_config(RallySourceConfig::default())
    }

    pub fn with_config(cfg: RallySourceConfig) -> Self {
        let now = Instant::now();
        Self {
            cfg,
            reader: None,
            conv: RallyConverter::new(),
            origin: now,
            last_ids: None,
            last_change: now,
            last_frame: None,
            named: None,
            blank_since: None,
            looked: None,
        }
    }

    fn lost(&mut self, why: impl Into<String>) -> SourceError {
        self.reader = None;
        self.blank_since = None;
        self.named = None;
        SourceError::NotAvailable(why.into())
    }
}

impl Default for RallySource {
    fn default() -> Self {
        Self::new()
    }
}

impl TelemetrySource for RallySource {
    fn info(&self) -> SourceInfo {
        SourceInfo {
            game: GameId::AcRally,
            id: SOURCE_ID,
            label: LABEL.into(),
            native_rate_hz: NATIVE_RATE_HZ,
        }
    }

    fn connect(&mut self) -> Result<(), SourceError> {
        self.reader = None;
        let mut reader = open_default_reader(self.cfg.dir.as_deref())?;
        let pages = match reader.read() {
            Ok(pages) => pages,
            Err(e) => {
                return Err(e);
            }
        };
        let id = pages.physics.packet_id;
        let moved = self.looked.replace(id).is_some_and(|before| before != id);
        match is_rally(&pages.physics) {
            Some(true) => {}
            Some(false) => {
                return Err(SourceError::NotAvailable(format!(
                    "ces pages ne sont pas celles de {LABEL} (températures en °C)"
                )))
            }
            None => {
                return Err(SourceError::NotAvailable(format!(
                    "{LABEL} : pas d'épreuve en cours (la voiture n'est pas simulée : \
                     menus, pause, replay ou zone d'arrêt)"
                )));
            }
        }
        if !moved {
            return Err(SourceError::NotAvailable(format!(
                "{LABEL} : ses pages ne bougent pas (jeu fermé, ou premier regard)"
            )));
        }
        let track = pages.statics.track;
        if crate::layout::text(&track).is_empty() {
            return Err(SourceError::NotAvailable(format!(
                "{LABEL} : pas d'épreuve en cours (le jeu ne publie pas son nom : chargement, \
                 menus, ou épreuve quittée)"
            )));
        }
        self.named = Some(pages.statics);
        tracing::info!("{LABEL} : {}", reader.describe());
        self.reader = Some(reader);
        self.conv = RallyConverter::new();
        self.last_ids = None;
        self.last_change = Instant::now();
        self.last_frame = None;
        self.blank_since = None;
        Ok(())
    }

    fn poll(&mut self) -> Result<Option<TelemetryFrame>, SourceError> {
        let Some(reader) = self.reader.as_mut() else {
            return Err(SourceError::NotAvailable("non connecté".into()));
        };
        let mut pages = match reader.read() {
            Ok(p) => p,
            Err(SourceError::NotAvailable(why)) => return Err(self.lost(why)),
            Err(e) => return Err(e),
        };
        self.looked = Some(pages.physics.packet_id);
        if is_rally(&pages.physics) == Some(false) {
            return Err(self.lost("un autre jeu a pris la place"));
        }
        // The game empties its static page when the stage is left: the stage keeps the
        // names it had until the pages stop moving.
        let track = pages.statics.track;
        if crate::layout::text(&track).is_empty() {
            if let Some(named) = self.named {
                pages.statics = named;
            }
        } else {
            self.named = Some(pages.statics);
        }
        let now = Instant::now();
        if is_blank(&pages.physics) {
            let since = *self.blank_since.get_or_insert(now);
            if now.duration_since(since) > self.cfg.idle_timeout {
                return Err(
                    self.lost("épreuve quittée (la voiture n'est plus simulée depuis un moment)")
                );
            }
        } else {
            self.blank_since = None;
        }
        let ids = (pages.physics.packet_id, pages.graphics.packet_id);
        if self.last_ids == Some(ids) {
            if now.duration_since(self.last_change) > self.cfg.stall_timeout {
                return Err(self.lost("plus rien ne bouge : le jeu a été fermé ?"));
            }
            return Ok(None);
        }
        self.last_ids = Some(ids);
        self.last_change = now;
        let min_gap = Duration::from_secs_f32(1.0 / NATIVE_RATE_HZ);
        if self
            .last_frame
            .is_some_and(|t| now.duration_since(t) < min_gap)
        {
            return Ok(None);
        }
        self.last_frame = Some(now);
        Ok(Some(self.conv.frame(
            &pages,
            now.duration_since(self.origin),
            SOURCE_ID,
        )))
    }

    fn poll_interval(&self) -> Duration {
        Duration::from_millis(2)
    }

    fn disconnect(&mut self) {
        self.reader = None;
    }
}
