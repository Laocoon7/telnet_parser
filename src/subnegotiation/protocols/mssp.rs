use std::collections::HashMap;

use crate::{
    subnegotiation::{SubnegotiationData, SubnegotiationParser},
    types::TelnetOption,
};

const MSSP_VAR: u8 = 1;
const MSSP_VAL: u8 = 2;

pub struct MSSPParser;

impl SubnegotiationParser for MSSPParser {
    fn parse(&self, option: TelnetOption, data: &[u8]) -> Option<SubnegotiationData> {
        if option != TelnetOption::MSSP {
            return None;
        }

        let mut map: HashMap<String, Vec<String>> = HashMap::new();
        let mut current_var = Vec::new();
        let mut current_val = Vec::new();
        let mut parsing_var = false;

        let mut push_current = |var: &[u8], val: &[u8]| {
            if !var.is_empty() {
                let key = String::from_utf8_lossy_owned(var.to_vec());
                let value = String::from_utf8_lossy_owned(val.to_vec());
                map.entry(key).or_default().push(value);
            }
        };

        for byte in data.iter().copied() {
            match byte {
                MSSP_VAR => {
                    if !current_var.is_empty() && !parsing_var {
                        push_current(&current_var, &current_val);
                        current_val.clear();
                    }
                    current_var.clear();
                    parsing_var = true;
                },
                MSSP_VAL => {
                    if !current_var.is_empty() && !parsing_var {
                        push_current(&current_var, &current_val);
                        current_val.clear();
                    }
                    parsing_var = false;
                },
                b => {
                    if parsing_var {
                        current_var.push(b);
                    } else {
                        current_val.push(b);
                    }
                },
            }
        }

        if !current_var.is_empty() && !parsing_var {
            push_current(&current_var, &current_val);
        }

        Some(SubnegotiationData::MSSP(map))
    }
}
