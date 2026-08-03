use crate::prelude::{SubnegotiationData, SubnegotiationParser, TelnetOption};

pub struct ATCPParser;

impl SubnegotiationParser for ATCPParser {
    fn parse(&self, option: TelnetOption, data: &[u8]) -> Option<SubnegotiationData> {
        if option != TelnetOption::ATCP {
            return None;
        }

        if data.is_empty() {
            return None;
        }

        let payload = String::from_utf8_lossy(data);
        let mut parts = payload.splitn(2, ' ');

        let message = parts.next().unwrap_or("").to_string();
        let payload_data = parts.next().unwrap_or("").to_string();

        if message.is_empty() {
            return None;
        }

        Some(SubnegotiationData::ATCP(message, payload_data))
    }
}
