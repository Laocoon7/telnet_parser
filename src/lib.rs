//! A stateful parser and protocol handler for the Telnet protocol (RFC 854).
//!
//! This library provides a non-blocking, event-driven state machine for
//! parsing incoming Telnet data streams. It handles protocol negotiation,
//! subnegotiations, and escaped characters, allowing you to feed it raw
//! bytes from a network socket and consume structured [`TelnetEvent`]s.

pub mod subnegotiation;
pub mod types;

mod negotiation_bytes;
pub use self::negotiation_bytes::*;

pub mod constants;

mod telnet;
pub use self::telnet::*;

pub mod prelude {
    pub use crate::Telnet;
    pub use crate::negotiation_bytes::NegotiationBytes;
    pub use crate::subnegotiation::{SubnegotiationData, SubnegotiationParser};
    pub use crate::types::*;
}
