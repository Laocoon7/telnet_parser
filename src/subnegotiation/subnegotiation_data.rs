use std::collections::HashMap;

use crate::{subnegotiation::protocols::TerminalTypeCommand, types::TelnetOption};

/// Strongly-typed representations of parsed subnegotiation payloads.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SubnegotiationData {
    /// Negotiate About Window Size (NAWS) - Contains (Width, Height).
    /// Defined in RFC 1073.
    Naws(u16, u16),

    /// Terminal Type (TTYPE) negotiation commands.
    /// Defined in RFC 1091.
    TerminalType(TerminalTypeCommand),

    /// Achaea Telnet Client Protocol (ATCP).
    /// Contains a tuple of `(Message, Payload)`. This is an older out-of-band
    /// communication protocol frequently used in MUDs.
    ATCP(String, String),

    /// Generic MUD Communication Protocol (GMCP), also known as ATCP2.
    /// Contains a tuple of `(Package.Message, JSON_Payload)`. This is the modern
    /// standard for out-of-band data transfer between MUD servers and clients.
    GMCP(String, String),

    /// MUD Server Status Protocol (MSSP).
    /// Contains a map of server metadata variables (e.g., "PLAYERS", "UPTIME", "CODEBASE").
    /// Maps a string key to a vector of string values, as MSSP variables can hold multiple values.
    MSSP(HashMap<String, Vec<String>>),

    /// MUD eXtension Protocol (MXP).
    /// Represents MXP subnegotiation, which enables the use of HTML-like tags,
    /// links, and advanced formatting directly within the text stream.
    MXP,

    /// A subnegotiation payload that is currently unparsed by the library,
    /// returning the raw bytes for the application to handle manually.
    Unknown(TelnetOption, Vec<u8>),
}
