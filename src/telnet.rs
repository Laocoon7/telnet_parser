use std::collections::VecDeque;

use crate::{
    constants::{BYTE_DO, BYTE_DONT, BYTE_IAC, BYTE_SB, BYTE_SE, BYTE_WILL, BYTE_WONT},
    subnegotiation::{SubnegotiationParser, SubnegotiationRegistry},
    types::{TelnetAction, TelnetError, TelnetEvent, TelnetOption, TelnetState},
};

/// A stateful Telnet protocol parser.
///
/// `Telnet` maintains an internal state machine to handle streaming data that might
/// be fragmented across multiple TCP packets. It buffers bytes as they come in and
/// emits parsed [`TelnetEvent`]s.
///
/// # Examples
///
/// ```
/// use my_telnet_crate::{Telnet, TelnetEvent};
///
/// let mut parser = Telnet::new();
/// parser.process(b"Hello ");
/// parser.process(&[255, 251, 1]); // IAC WILL ECHO
///
/// while let Some(event) = parser.take_event() {
///     match event {
///         TelnetEvent::Data(data) => println!("Got data: {:?}", data),
///         TelnetEvent::Negotiation(action, option) => println!("Negotiation: {:?} {:?}", action, option),
///         _ => {}
///     }
/// }
/// ```
#[derive(Default)]
pub struct Telnet {
    /// Queue of parsed events ready to be consumed by the application.
    events: VecDeque<TelnetEvent>,
    /// The current phase of the internal state machine.
    state: TelnetState,
    /// Buffer holding normal data or subnegotiation payload data currently being built.
    processed_buffer: Vec<u8>,
    /// [SubnegotiationRegistry] for identifying sub protocols.
    registry: SubnegotiationRegistry,
}

impl Telnet {
    /// Creates a new, default stateful Telnet parser.
    pub fn new() -> Self {
        Self::default()
    }

    /// Pops the oldest parsed event from the queue, returning `None` if the queue is empty.
    pub fn take_event(&mut self) -> Option<TelnetEvent> {
        self.events.pop_front()
    }

    /// Returns `true` if there are no parsed events currently waiting in the queue.
    pub fn is_empty(&self) -> bool {
        self.events.is_empty()
    }

    pub fn register_protocol(&mut self, parser: impl SubnegotiationParser + 'static) {
        self.registry.register(parser);
    }

    /// Consumes a raw byte slice (usually direct from a network socket), advances the
    /// internal state machine, and potentially generates new [`TelnetEvent`]s.
    pub fn process(&mut self, buffer: &[u8]) {
        for &byte in buffer {
            match self.state {
                TelnetState::NormalData => {
                    if byte == BYTE_IAC {
                        self.flush_normal_data();
                        self.state = TelnetState::IAC;
                    } else {
                        self.processed_buffer.push(byte);
                    }
                },
                TelnetState::IAC => match byte {
                    BYTE_WILL => self.state = TelnetState::Will,
                    BYTE_WONT => self.state = TelnetState::Wont,
                    BYTE_DO => self.state = TelnetState::Do,
                    BYTE_DONT => self.state = TelnetState::Dont,
                    BYTE_SB => self.state = TelnetState::SB,
                    BYTE_IAC => {
                        // Escaped IAC byte in normal stream
                        self.processed_buffer.push(BYTE_IAC);
                        self.state = TelnetState::NormalData;
                    },
                    _ => {
                        self.push_event(TelnetEvent::UnknownIAC(byte));
                        self.state = TelnetState::NormalData;
                    },
                },
                TelnetState::Will => self.finish_negotiation(TelnetAction::Will, byte),
                TelnetState::Wont => self.finish_negotiation(TelnetAction::Wont, byte),
                TelnetState::Do => self.finish_negotiation(TelnetAction::Do, byte),
                TelnetState::Dont => self.finish_negotiation(TelnetAction::Dont, byte),

                TelnetState::SB => {
                    let opt = TelnetOption::parse(byte);
                    self.state = TelnetState::SBData(opt);
                },
                TelnetState::SBData(opt) => {
                    if byte == BYTE_IAC {
                        self.state = TelnetState::SBDataIAC(opt);
                    } else {
                        self.processed_buffer.push(byte);
                    }
                },
                TelnetState::SBDataIAC(opt) => match byte {
                    BYTE_SE => {
                        let data = std::mem::take(&mut self.processed_buffer);
                        let parsed_sub = self.registry.parse(opt, &data);
                        self.push_event(TelnetEvent::Subnegotiation(parsed_sub));
                        self.state = TelnetState::NormalData;
                    },
                    BYTE_IAC => {
                        // Escaped IAC inside SB data
                        self.processed_buffer.push(BYTE_IAC);
                        self.state = TelnetState::SBData(opt);
                    },
                    b => {
                        self.push_event(TelnetEvent::Error(TelnetError::UnexpectedByte(b)));
                        self.state = TelnetState::SBData(opt);
                    },
                },
            }
        }

        // Flush any remaining unescaped normal data at end of packet batch
        if self.state == TelnetState::NormalData {
            self.flush_normal_data();
        }
    }

    /// Internal helper to finalize a 3-byte negotiation sequence and push the event.
    fn finish_negotiation(&mut self, action: TelnetAction, byte: u8) {
        let opt = TelnetOption::parse(byte);
        self.push_event(TelnetEvent::Negotiation(action, opt));
        self.state = TelnetState::NormalData;
    }

    /// Internal helper to drain the processed buffer into a `Data` event if it isn't empty.
    fn flush_normal_data(&mut self) {
        if !self.processed_buffer.is_empty() {
            let data = std::mem::take(&mut self.processed_buffer);
            self.push_event(TelnetEvent::Data(data));
        }
    }

    /// Internal helper to queue a completed event for the consumer.
    fn push_event(&mut self, event: TelnetEvent) {
        self.events.push_back(event);
    }
}

#[cfg(test)]
mod tests {
    use crate::constants::*;
    use crate::prelude::*;
    use crate::subnegotiation::protocols::*;

    #[test]
    fn test_normal_data_only() {
        let mut telnet = Telnet::new();
        let input = b"Hello, World!";

        telnet.process(input);

        assert_eq!(
            telnet.take_event(),
            Some(TelnetEvent::Data(b"Hello, World!".to_vec()))
        );
        assert_eq!(telnet.take_event(), None);
    }

    #[test]
    fn test_escaped_iac_in_normal_data() {
        let mut telnet = Telnet::new();
        // Bytes: "Hello " + IAC IAC + " World"
        let input = [
            72, 101, 108, 108, 111, 32, BYTE_IAC, BYTE_IAC, 32, 87, 111, 114, 108, 100,
        ];

        telnet.process(&input);

        // Data prior to IAC IAC
        assert_eq!(
            telnet.take_event(),
            Some(TelnetEvent::Data(b"Hello ".to_vec()))
        );
        // Escaped IAC (0xFF) concatenated with remaining data
        let mut expected = vec![BYTE_IAC];
        expected.extend_from_slice(b" World");

        assert_eq!(telnet.take_event(), Some(TelnetEvent::Data(expected)));
        assert_eq!(telnet.take_event(), None);
    }

    #[test]
    fn test_negotiations_will_wont_do_dont() {
        let mut telnet = Telnet::new();
        let input = [
            BYTE_IAC, BYTE_WILL, 1, // WILL ECHO
            BYTE_IAC, BYTE_DO, 3, // DO SUPPRESS-GO-AHEAD
            BYTE_IAC, BYTE_WONT, 1, // WONT ECHO
            BYTE_IAC, BYTE_DONT, 3, // DONT SUPPRESS-GO-AHEAD
        ];

        telnet.process(&input);

        assert_eq!(
            telnet.take_event(),
            Some(TelnetEvent::Negotiation(
                TelnetAction::Will,
                TelnetOption::parse(1)
            ))
        );
        assert_eq!(
            telnet.take_event(),
            Some(TelnetEvent::Negotiation(
                TelnetAction::Do,
                TelnetOption::parse(3)
            ))
        );
        assert_eq!(
            telnet.take_event(),
            Some(TelnetEvent::Negotiation(
                TelnetAction::Wont,
                TelnetOption::parse(1)
            ))
        );
        assert_eq!(
            telnet.take_event(),
            Some(TelnetEvent::Negotiation(
                TelnetAction::Dont,
                TelnetOption::parse(3)
            ))
        );
        assert_eq!(telnet.take_event(), None);
    }

    #[test]
    fn test_subnegotiation_payload_ttype_is() {
        let mut telnet = Telnet::new();
        // IAC SB 24 (Terminal Type) 0 (IS) 'V' 'T' '1' '0' '0' IAC SE
        let input = [
            BYTE_IAC, BYTE_SB, 24, 0, b'V', b'T', b'1', b'0', b'0', BYTE_IAC, BYTE_SE,
        ];

        telnet.process(&input);

        assert_eq!(
            telnet.take_event(),
            Some(TelnetEvent::Subnegotiation(
                SubnegotiationData::TerminalType(TerminalTypeCommand::Is("VT100".to_string()))
            ))
        );
        assert_eq!(telnet.take_event(), None);
    }

    #[test]
    fn test_subnegotiation_with_escaped_iac_unknown_opt() {
        let mut telnet = Telnet::new();
        // Option 255 (EXOPL) to test the Unknown fallback parser handling escaped IACs
        let input = [
            BYTE_IAC, BYTE_SB, 255, b'A', BYTE_IAC, BYTE_IAC, b'B', BYTE_IAC, BYTE_SE,
        ];

        telnet.process(&input);

        let expected_payload = vec![b'A', BYTE_IAC, b'B'];
        assert_eq!(
            telnet.take_event(),
            Some(TelnetEvent::Subnegotiation(SubnegotiationData::Unknown(
                TelnetOption::parse(255),
                expected_payload
            )))
        );
        assert_eq!(telnet.take_event(), None);
    }

    #[test]
    fn test_stream_fragmentation_across_calls() {
        let mut telnet = Telnet::new();

        // Chunk 1 ends right in the middle of IAC WILL ...
        telnet.process(&[b'H', b'i', BYTE_IAC]);
        // Chunk 2 finishes WILL 1 and starts subnegotiation payload (TTYPE 0 (IS))
        telnet.process(&[BYTE_WILL, 1, BYTE_IAC, BYTE_SB, 24, 0, b'F']);
        // Chunk 3 finishes subnegotiation and sends trailing normal data
        telnet.process(&[b'o', b'o', BYTE_IAC, BYTE_SE, b'!', b'!']);

        // 1. Data prior to IAC
        assert_eq!(telnet.take_event(), Some(TelnetEvent::Data(b"Hi".to_vec())));

        // 2. Negotiation finished in chunk 2
        assert_eq!(
            telnet.take_event(),
            Some(TelnetEvent::Negotiation(
                TelnetAction::Will,
                TelnetOption::parse(1)
            ))
        );

        // 3. Subnegotiation finished in chunk 3
        assert_eq!(
            telnet.take_event(),
            Some(TelnetEvent::Subnegotiation(
                SubnegotiationData::TerminalType(TerminalTypeCommand::Is("Foo".to_string()))
            ))
        );

        // 4. Trailing data from chunk 3
        assert_eq!(telnet.take_event(), Some(TelnetEvent::Data(b"!!".to_vec())));

        assert_eq!(telnet.take_event(), None);
    }

    #[test]
    fn test_unknown_iac_command() {
        let mut telnet = Telnet::new();
        // 241 = NOP (or an unhandled command byte)
        let input = [BYTE_IAC, 241];

        telnet.process(&input);

        assert_eq!(telnet.take_event(), Some(TelnetEvent::UnknownIAC(241)));
        assert_eq!(telnet.take_event(), None);
    }
}
