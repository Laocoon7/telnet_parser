use crate::{
    subnegotiation::{SubnegotiationData, SubnegotiationParser},
    types::TelnetOption,
};

pub struct TTypeParser;

impl SubnegotiationParser for TTypeParser {
    fn parse(&self, option: TelnetOption, data: &[u8]) -> Option<SubnegotiationData> {
        if option != TelnetOption::TTYPE {
            return None;
        }

        if data.is_empty() {
            return None;
        }

        match data[0] {
            0 => {
                let name = String::from_utf8_lossy_owned(data[1..].to_vec());
                Some(SubnegotiationData::TerminalType(TerminalTypeCommand::Is(
                    name,
                )))
            },
            1 => Some(SubnegotiationData::TerminalType(TerminalTypeCommand::Send)),
            cmd => Some(SubnegotiationData::TerminalType(
                TerminalTypeCommand::Unknown(cmd),
            )),
        }
    }
}

/// Commands associated with the Terminal Type (TTYPE) option.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TerminalTypeCommand {
    /// Client declaring its terminal type (0), e.g., "xterm" or "VT100".
    Is(String),
    /// Server requesting the client to send its terminal type (1).
    Send,
    /// An unrecognized TTYPE command byte.
    Unknown(u8),
}
