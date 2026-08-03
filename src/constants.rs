/// Interpret As Command (IAC). The escape character initiating a Telnet command.
pub const BYTE_IAC: u8 = 255;
/// Refusal to perform, or continue performing, the indicated option.
pub const BYTE_DONT: u8 = 254;
/// Request that the other party perform, or confirmation that you are expecting
/// the other party to perform, the indicated option.
pub const BYTE_DO: u8 = 253;
/// Refusal to perform, or continue performing, the indicated option.
pub const BYTE_WONT: u8 = 252;
/// Indicates the desire to begin performing, or confirmation that you are now
/// performing, the indicated option.
pub const BYTE_WILL: u8 = 251;
/// Subnegotiation of the indicated option begins.
pub const BYTE_SB: u8 = 250;
/// End of subnegotiation parameters.
pub const BYTE_SE: u8 = 240;
