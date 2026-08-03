use crate::constants::{BYTE_DO, BYTE_DONT, BYTE_IAC, BYTE_SB, BYTE_SE, BYTE_WILL, BYTE_WONT};

/// Represents a Telnet command action used in option negotiation (RFC 854).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TelnetAction {
    IAC,
    /// Desire to begin performing, or confirmation of performing an option.
    Will,
    /// Refusal to perform, or continue performing an option.
    Wont,
    /// Request the other party perform, or confirmation of expecting them to perform an option.
    Do,
    /// Demand that the other party stop performing, or refusal to expect them to perform an option.
    Dont,

    /// Subnegotiation Begin (SB).
    /// Indicates that what follows is the subnegotiation payload for a specific option.
    SB,

    /// Subnegotiation End (SE).
    /// Marks the end of an active subnegotiation sequence.
    SE,
}

impl TelnetAction {
    /// Returns the standard RFC 854 byte representation of the action.
    pub fn as_byte(&self) -> u8 {
        match *self {
            TelnetAction::IAC => BYTE_IAC,
            TelnetAction::Will => BYTE_WILL,
            TelnetAction::Wont => BYTE_WONT,
            TelnetAction::Do => BYTE_DO,
            TelnetAction::Dont => BYTE_DONT,
            TelnetAction::SB => BYTE_SB,
            TelnetAction::SE => BYTE_SE,
        }
    }
}
