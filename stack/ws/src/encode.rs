//! Writing frames, for the server side: no mask (RFC 6455 section 5.1).
//!
//! Owns: `Encoder` and `SendError`.
//! Never absorbs: what may be sent after the peer's close, which is
//! `connection`, or the socket.
//! The properties it keeps, tested in `tests.rs`: every byte string that it
//! returns is a frame that `Decoder` (as a client) reads back, with the
//! length in its shortest form, no mask, no reserved bit; a text frame takes
//! `&str`, so its message is UTF-8 in whatever fragments; a message is one
//! frame, or a first frame, continuations and a last one with FIN, and
//! the encoder refuses a second message begun inside an unfinished one;
//! control frames carry at most 125 bytes, and may come between fragments;
//! a close frame takes a `CloseCode`, so no code that may not be on the wire,
//! and a reason that leaves the body within 125 bytes; after a close frame
//! nothing else is written (section 5.5.1).

use crate::close::CloseCode;
use crate::frame::{Opcode, MAX_CONTROL};

/// Why a frame was not written. The encoder is left as it was.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SendError {
    /// A close frame went out already: nothing may follow it.
    Closed,
    /// The peer's close frame came first: it reads no ping or pong now.
    PeerClosed,
    /// A message of another type is unfinished: send its last fragment first.
    Interleaved,
    /// A control frame body over 125 bytes: a ping or pong payload, or a
    /// close reason over 123.
    TooLong,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Open {
    Text,
    Binary,
}

/// Writes frames for a server. See the module doc.
#[derive(Debug, Default)]
pub struct Encoder {
    /// The type of the message whose last fragment is not yet sent.
    open: Option<Open>,
    closed: bool,
}

impl Encoder {
    pub fn new() -> Encoder {
        Encoder::default()
    }

    /// Whether a close frame has been written.
    pub fn is_closed(&self) -> bool {
        self.closed
    }

    /// A text fragment: the first of a message if none is open, then the
    /// next one. `last` ends the message. A whole message is `text(s, true)`.
    pub fn text(&mut self, text: &str, last: bool) -> Result<Vec<u8>, SendError> {
        self.data(Open::Text, text.as_bytes(), last)
    }

    /// A binary fragment; see `text`.
    pub fn binary(&mut self, data: &[u8], last: bool) -> Result<Vec<u8>, SendError> {
        self.data(Open::Binary, data, last)
    }

    fn data(&mut self, kind: Open, data: &[u8], last: bool) -> Result<Vec<u8>, SendError> {
        if self.closed {
            return Err(SendError::Closed);
        }
        let opcode = match (self.open, kind) {
            (None, Open::Text) => Opcode::Text,
            (None, Open::Binary) => Opcode::Binary,
            (Some(open), kind) if open == kind => Opcode::Continuation,
            _ => return Err(SendError::Interleaved),
        };
        self.open = if last { None } else { Some(kind) };
        Ok(frame(opcode, last, data))
    }

    /// A ping. It may come between the fragments of a message.
    pub fn ping(&mut self, data: &[u8]) -> Result<Vec<u8>, SendError> {
        self.control(Opcode::Ping, data)
    }

    /// A pong; the answer to a ping carries that ping's payload (section 5.5.3).
    pub fn pong(&mut self, data: &[u8]) -> Result<Vec<u8>, SendError> {
        self.control(Opcode::Pong, data)
    }

    fn control(&mut self, opcode: Opcode, data: &[u8]) -> Result<Vec<u8>, SendError> {
        if self.closed {
            return Err(SendError::Closed);
        }
        if data.len() > MAX_CONTROL {
            return Err(SendError::TooLong);
        }
        Ok(frame(opcode, true, data))
    }

    /// A close frame with a code and a reason; nothing can follow it.
    pub fn close(&mut self, code: CloseCode, reason: &str) -> Result<Vec<u8>, SendError> {
        if self.closed {
            return Err(SendError::Closed);
        }
        if reason.len() + 2 > MAX_CONTROL {
            return Err(SendError::TooLong);
        }
        let mut body = code.get().to_be_bytes().to_vec();
        body.extend_from_slice(reason.as_bytes());
        self.closed = true;
        Ok(frame(Opcode::Close, true, &body))
    }

    /// A close frame with no body: the reply to a close that had no code.
    pub fn close_without_code(&mut self) -> Result<Vec<u8>, SendError> {
        if self.closed {
            return Err(SendError::Closed);
        }
        self.closed = true;
        Ok(frame(Opcode::Close, true, &[]))
    }
}

/// One frame, unmasked, with the shortest length (section 5.2).
fn frame(opcode: Opcode, fin: bool, payload: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(payload.len() + 10);
    out.push(if fin { 0x80 } else { 0 } | opcode as u8);
    match payload.len() {
        n if n < 126 => out.push(n as u8),
        n if n < 65536 => {
            out.push(126);
            out.extend_from_slice(&(n as u16).to_be_bytes());
        }
        n => {
            out.push(127);
            out.extend_from_slice(&(n as u64).to_be_bytes());
        }
    }
    out.extend_from_slice(payload);
    out
}
