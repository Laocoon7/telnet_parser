use crate::types::{TelnetAction, TelnetOption};

/// A stack-allocated buffer containing a formatted Telnet option negotiation sequence.
///
/// This guarantees zero-allocation packet construction for 2- or 3-byte Telnet commands.
pub struct NegotiationBytes {
    pub data: [u8; 3],
    pub len: usize,
}

impl NegotiationBytes {
    /// Constructs an `IAC WILL <option>` sequence.
    /// Indicates the desire to begin performing, or confirmation of performing, the option.
    pub fn new_will(option: TelnetOption) -> Self {
        Self {
            data: [
                TelnetAction::IAC.as_byte(),
                TelnetAction::Will.as_byte(),
                option.as_byte(),
            ],
            len: 3,
        }
    }

    /// Constructs an `IAC WONT <option>` sequence.
    /// Indicates the refusal to perform, or continue performing, the option.
    pub fn new_wont(option: TelnetOption) -> Self {
        Self {
            data: [
                TelnetAction::IAC.as_byte(),
                TelnetAction::Wont.as_byte(),
                option.as_byte(),
            ],
            len: 3,
        }
    }

    /// Constructs an `IAC DO <option>` sequence.
    /// Requests that the other party begin performing, or confirms expecting them to perform, the option.
    pub fn new_do(option: TelnetOption) -> Self {
        Self {
            data: [
                TelnetAction::IAC.as_byte(),
                TelnetAction::Do.as_byte(),
                option.as_byte(),
            ],
            len: 3,
        }
    }

    /// Constructs an `IAC DONT <option>` sequence.
    /// Demands that the other party stop performing, or refuses to expect them to perform, the option.
    pub fn new_dont(option: TelnetOption) -> Self {
        Self {
            data: [
                TelnetAction::IAC.as_byte(),
                TelnetAction::Dont.as_byte(),
                option.as_byte(),
            ],
            len: 3,
        }
    }

    /// Constructs an `IAC SB <option>` sequence.
    /// Marks the beginning of a subnegotiation payload for the specified option.
    pub fn new_sb(option: TelnetOption) -> Self {
        Self {
            data: [
                TelnetAction::IAC.as_byte(),
                TelnetAction::SB.as_byte(),
                option.as_byte(),
            ],
            len: 3,
        }
    }

    /// Constructs an `IAC SE` sequence.
    /// Marks the end of an active subnegotiation payload.
    pub fn new_se() -> Self {
        Self {
            data: [TelnetAction::IAC.as_byte(), TelnetAction::SE.as_byte(), 0],
            len: 2,
        }
    }

    pub fn as_bytes(&self) -> &[u8] {
        &self.data[..self.len]
    }
}
