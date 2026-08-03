use crate::types::TelnetOption;

/// Represents the internal DFA (Deterministic Finite Automaton) state of the Telnet parser.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[allow(clippy::upper_case_acronyms)]
pub enum TelnetState {
    /// The parser is consuming standard data stream bytes.
    #[default]
    NormalData,
    /// The parser just received an IAC (Interpret As Command) byte and is awaiting a command.
    IAC,
    /// The parser is expecting a WILL negotiation byte.
    Will,
    /// The parser is expecting a WONT negotiation byte.
    Wont,
    /// The parser is expecting a DO negotiation byte.
    Do,
    /// The parser is expecting a DONT negotiation byte.
    Dont,
    /// The parser entered a subnegotiation phase (IAC SB) and is expecting a TelnetOption byte.
    SB,
    /// The parser is consuming subnegotiation payload data for the associated option.
    SBData(TelnetOption),
    /// The parser received an IAC byte while inside a subnegotiation, expecting an SE (Subnegotiation End)
    /// or an escaped IAC.
    SBDataIAC(TelnetOption),
}
