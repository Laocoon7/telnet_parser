use std::fmt::Display;

/// Errors that can occur during Telnet protocol parsing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TelnetError {
    /// Encountered an unexpected byte immediately following an IAC byte while inside
    /// a subnegotiation (SB) sequence. Only IAC or SE are typically expected here.
    UnexpectedByte(u8),
}

impl Display for TelnetError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            TelnetError::UnexpectedByte(b) => write!(f, "Unexpected byte after IAC inside SB: ({})", b),
        }
    }
}
