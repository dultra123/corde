//! DiRT Rally 2.0 for Corde.
//!
//! The game publishes no shared memory. It **sends** its telemetry as UDP packets to an
//! address and a port written in its own configuration file — nothing is sent until the
//! driver adds that line (see `docs/JEUX.md`). Corde **listens** for them:
//!
//! * on **this machine only** (`127.0.0.1`), on one port (20780 unless told otherwise);
//! * **without ever answering**: the socket is only read;
//! * taking only datagrams of the size of a packet whose numbers are those of a car
//!   ([`packet`]).
//!
//! A stage has no laps: each run is a lap, as for the other rally game ([`convert`]).
//! Nothing in a packet names the car or the stage: a stage is told by its length, a car by
//! its rev limit.
//!
//! **Not verified against the running game yet**: the layout of the packet is rewritten
//! from what independent readers agree on; how the game says a stage is finished is
//! listened for in every way it could (see [`convert`]). While the game is experimental,
//! the source keeps a copy of the packets of the last stages in Corde's own data folder
//! ([`capture`]) so that a first try can be read back.
//!
//! ADR 0020 § J.

pub mod capture;
pub mod convert;
pub mod fake;
pub mod packet;
pub mod source;

pub use convert::DirtConverter;
pub use packet::{Packet, PacketError, PACKET_SIZE};
pub use source::{DirtSource, DirtSourceConfig, DEFAULT_PORT, SOURCE_ID};
