use crate::{
    subnegotiation::{
        SubnegotiationData, SubnegotiationParser,
        protocols::{ATCPParser, GMCPParser, MSSPParser, MXPParser, NawsParser, TTypeParser},
    },
    types::TelnetOption,
};

/// A registry that manages and dispatches Telnet subnegotiation parsers.
///
/// The registry allows for dynamic registration of parsers. When raw subnegotiation
/// data is received, the registry iterates through its available parsers until
/// one successfully decodes the payload.
pub struct SubnegotiationRegistry {
    /// The ordered collection of registered subnegotiation parsers.
    pub parsers: Vec<Box<dyn SubnegotiationParser>>,
}

impl SubnegotiationRegistry {
    /// Creates a new, empty `SubnegotiationRegistry` with no registered parsers.
    pub fn new() -> Self {
        Self {
            parsers: Vec::new(),
        }
    }

    /// Registers a new parser with the registry.
    ///
    /// Parsers are evaluated in the order they are registered. You can use this
    /// to add custom protocol parsers alongside or instead of the default ones.
    pub fn register(&mut self, parser: impl SubnegotiationParser + 'static) {
        self.parsers.push(Box::new(parser));
    }

    /// Attempts to parse raw subnegotiation data using the registered parsers.
    ///
    /// This method iterates through all registered parsers. If a parser successfully
    /// handles the data (returns `Some`), that parsed data is immediately returned.
    /// If no parser recognizes the option or successfully parses the payload, it
    /// falls back to returning `SubnegotiationData::Unknown` with the raw bytes.
    pub fn parse(&self, option: TelnetOption, data: &[u8]) -> SubnegotiationData {
        for parser in self.parsers.iter() {
            if let Some(data) = parser.parse(option, data) {
                return data;
            }
        }
        SubnegotiationData::Unknown(option, data.to_vec())
    }
}

impl Default for SubnegotiationRegistry {
    /// Creates a `SubnegotiationRegistry` pre-populated with all standard parsers.
    fn default() -> Self {
        let mut s = Self::new();
        s.register(ATCPParser);
        s.register(GMCPParser);
        s.register(MSSPParser);
        s.register(MXPParser);
        s.register(NawsParser);
        s.register(TTypeParser);
        s
    }
}
