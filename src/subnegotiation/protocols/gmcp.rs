use crate::prelude::{SubnegotiationData, SubnegotiationParser, TelnetOption};

pub struct GMCPParser;

impl SubnegotiationParser for GMCPParser {
    fn parse(&self, option: TelnetOption, data: &[u8]) -> Option<SubnegotiationData> {
        if option != TelnetOption::GMCP {
            return None;
        }

        if data.is_empty() {
            return None;
        }

        let payload = String::from_utf8_lossy(data);
        let mut parts = payload.splitn(2, ' ');

        let message = parts.next().unwrap_or("").to_string();
        let json_data = parts.next().unwrap_or("").to_string();

        if message.is_empty() {
            return None;
        }

        Some(SubnegotiationData::GMCP(message, json_data))
    }
}
