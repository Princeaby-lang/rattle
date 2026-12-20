//! `ws`: the WebSocket protocol (RFC 6455) for the Rattle back end, as pure
//! code with no socket in it. See issue #274 (part of #69).
//!
//! Owns: the server's opening handshake (`handshake`), reading frames from
//! bytes and putting messages together (`decode`), writing frames
//! (`encode`), the closing handshake as a state machine (`connection`) and
//! what a close frame may hold (`close`). All of it is pure: no socket, no
//! clock, no thread. `http` is used only for the request it reads and the
//! response it writes. The `server` crate does the I/O; it does not call
//! this crate yet.
//!
//! Not here: extensions (`permessage-deflate` and the rest: no extension is
//! offered, and a reserved bit is an error), the client's side of the
//! handshake, masking of what a client writes, and a clock for pings and for
//! a peer that never answers a close.
//!
//! Like `http`, these files are Rattle's Rust dialect (`.rs`), so rustc
//! builds them today; contracts come when a file is renamed to `.rt`.

mod base64;
pub mod close;
pub mod connection;
pub mod decode;
pub mod encode;
mod frame;
pub mod handshake;
mod sha1;
mod utf8;

#[cfg(test)]
mod tests;
