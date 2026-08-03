use crate::{
    subnegotiation::{SubnegotiationData, SubnegotiationParser},
    types::TelnetOption,
};

pub struct NawsParser;

impl SubnegotiationParser for NawsParser {
    fn parse(&self, option: TelnetOption, data: &[u8]) -> Option<SubnegotiationData> {
        if option != TelnetOption::NAWS {
            return None;
        }

        if data.len() == 4 {
            let width = u16::from_be_bytes([data[0], data[1]]);
            let height = u16::from_be_bytes([data[2], data[3]]);
            return Some(SubnegotiationData::Naws(width, height));
        }

        None
    }
}
