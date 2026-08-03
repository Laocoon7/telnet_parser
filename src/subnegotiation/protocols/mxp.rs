use crate::prelude::{SubnegotiationData, SubnegotiationParser, TelnetOption};

pub struct MXPParser;

impl SubnegotiationParser for MXPParser {
    fn parse(&self, option: TelnetOption, _data: &[u8]) -> Option<SubnegotiationData> {
        if option == TelnetOption::MXP { Some(SubnegotiationData::MXP) } else { None }
    }
}
