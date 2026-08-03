use crate::{subnegotiation::SubnegotiationData, types::TelnetOption};

/// A trait for implementing Telnet subnegotiation protocol parsers.
///
/// Any struct implementing this trait can be registered with the `SubnegotiationRegistry`
/// to extend or override the default protocol parsing logic. The `Send + Sync` bounds
/// ensure that parsers can be safely shared and executed across multiple threads.
pub trait SubnegotiationParser: Send + Sync {
    /// Attempts to parse the given raw subnegotiation payload.
    ///
    /// # Arguments
    ///
    /// * `option` - The specific `TelnetOption` that triggered this subnegotiation.
    /// * `data` - The raw byte payload of the subnegotiation (excluding the standard IAC SB/SE bytes).
    ///
    /// # Returns
    ///
    /// * `Some(SubnegotiationData)` if the parser recognizes the option and successfully
    ///   decodes the payload.
    /// * `None` if the parser does not support the given option, or if the payload is invalid.
    ///   Returning `None` allows the `SubnegotiationRegistry` to fall through and try the next
    ///   registered parser.
    fn parse(&self, option: TelnetOption, data: &[u8]) -> Option<SubnegotiationData>;
}
