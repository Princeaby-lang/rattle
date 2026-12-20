# ws

The WebSocket protocol ([RFC 6455](https://www.rfc-editor.org/rfc/rfc6455), with its errata) for the Rattle back end, with no I/O: read the client's handshake, answer it, read frames in any split, write frames, and keep the closing handshake straight. It owns no socket and no clock. The [`server`](../server/README.md) crate will own the socket; it does not hand over a connection yet (see "Not here"). Tracking: [#274](https://github.com/openrattleorg/rattle/issues/274), part of [#69](https://github.com/openrattleorg/rattle/issues/69).

| Module | What it does |
|---|---|
| `handshake` | `accept(&request, &["chat"])` checks every condition of RFC 6455 section 4.2.1 and returns a `Handshake`, or a `Refusal` whose `response()` is the answer to send (400, 405, 426 or 403). `Handshake::response()` is the `101` |
| `decode` | `Decoder::new(Role::Server, Limits::new(1 << 20))`, then `feed(bytes)`: it returns how many bytes it used and the next `Event` (a whole `Message`, a `Ping`, a `Pong` or the `Close`). Fragments are put together, and the text is checked as UTF-8 as it arrives |
| `encode` | `Encoder` writes the server's frames (no mask). `text(s, last)` and `binary(b, last)` write a whole message or its fragments; `ping`, `pong` and `close` write control frames |
| `connection` | `Connection::server(limits)` joins the two and keeps the closing handshake: `receive`, `answer` (the pong or the close that an event is owed), `fail` (the close frame for a fault of the peer) |
| `close` | `CloseCode`, which can only hold a code that may be on the wire, and `Error`, which says what the peer did wrong and the close code for it |

```rust
let handshake = ws::handshake::accept(&request, &["chat"])?;      // else send `Refusal::response()`
if !handshake.origin_is_one_of(&["https://app.example.com"]) {     // see "Origin" below
    return Ok(ws::handshake::Refusal::Forbidden.response());
}
let reply = handshake.response();                                  // write it, then switch to frames
let mut conn = ws::connection::Connection::server(ws::decode::Limits::new(1 << 20));
// For each read from the socket, until `conn.state()` is `Closed`:
while !input.is_empty() {
    match conn.receive(input) {
        Ok((used, event)) => {
            input = &input[used..];
            if let Some(event) = event {
                if let Some(frame) = conn.answer(&event) { write(frame) }   // pong, or our close
                // hand `Event::Message` to the application
            }
        }
        Err(error) => { if let Some(frame) = conn.fail(error) { write(frame) } break }
    }
}
```

## Origin

A browser does not apply the same-origin policy to a WebSocket, and it sends the user's cookies with the handshake. A script on any page can open a socket to your server as the signed-in user and read what comes back (cross-site WebSocket hijacking). The `Origin` header, which the browser sets and a page cannot forge, is the only way for the server to tell. So `accept` does not decide: it hands `Handshake::origin` to the caller, and the caller must check it (`origin_is_one_of` compares whole origins, never a prefix) before it writes `response()`. No `Origin` means the client is not a browser, and `null` is the origin of sandboxed pages: both are the caller's decision, and neither is "allowed" by `origin_is_one_of`.

## What it refuses

| Handshake (4.2.1) | Answer |
|---|---|
| Not `GET` | 405, `Allow: GET` |
| HTTP/1.0, a body, no or two `Host`, no `websocket` in `Upgrade`, no `upgrade` in `Connection`, no or two `Sec-WebSocket-Key`, a key that is not the canonical base64 of 16 bytes, two `Origin`, a bad `Sec-WebSocket-Protocol` or `Sec-WebSocket-Extensions` list, no or two or a malformed `Sec-WebSocket-Version` | 400 |
| `Sec-WebSocket-Version` other than 13 | 426 with `Sec-WebSocket-Version: 13` (section 4.4), and the `Upgrade` and `Connection` fields that a 426 needs (RFC 9110 sections 15.5.22 and 7.8) |
| An origin the caller does not accept | 403 (`Refusal::Forbidden`, the caller's choice) |

Lists (`Connection`, `Upgrade`, `Sec-WebSocket-Protocol`) may be split over several lines and commas, in any case. The subprotocol is the first of the client's, in its order, that the caller supports; if none, no field and no failure. Extensions are checked for their grammar and never accepted: the answer has no `Sec-WebSocket-Extensions`.

| Frame | Close code |
|---|---|
| A reserved bit or opcode; a client frame not masked or a server frame masked; a length not in its shortest form or with its top bit set; a control frame over 125 bytes or without FIN; a continuation with nothing to continue; a new message inside an unfinished one; a close body of one byte or with a code that may not be on the wire (0 to 999, 1004 to 1006, 1015 and up to 2999, 5000 and up); any byte after a close | 1002 |
| Text, or a close reason, that is not UTF-8, found at the first byte that cannot be valid, across fragment borders | 1007 |
| A frame over `Limits::max_frame`, or a message over `Limits::max_message`, found when the header is read | 1009 |

The decoder never holds more than `max_message` bytes, one control payload (125) and a header (14), whatever the peer sends and however the bytes are split. Control frames may come between the fragments of a message. `CloseCode` holds 1000 to 1003, 1007 to 1014 (the IANA registry adds 1012 to 1014) and 3000 to 4999, so neither side of this crate can write a 1005, a 1006 or a 1015.

The errata of RFC 6455 that matter here are applied: 3150 (the key printed in section 4.1 has pad bits that are not zero; a key has to be canonical base64, so that one is refused), 3432 (the "masked Ping response" of section 5.7 is a Pong), 3433 and 11.3.2 (several `Sec-WebSocket-Extensions` lines are one list), 6997 (a quoted-string parameter value need not be a token) and 3227 (1011 may come from either side). Erratum 7262, still only reported, asks whether a close reason may be anything but UTF-8; it has to be UTF-8 here, as the Autobahn suite (7.5.1) expects.

## The closing handshake

| State | May send | May receive |
|---|---|---|
| `Open` | everything | everything |
| `CloseSent` | nothing | everything, until the peer's close |
| `CloseReceived` | data and our close, no ping or pong | nothing: any byte is an error |
| `Closed` | nothing | nothing: close the TCP connection |

A ping is answered with a pong of the same payload while the state is `Open`. A close is answered with a close that echoes its code, once, and never a second close frame is written, not even after a fault. A server closes the TCP connection as soon as the state is `Closed` (RFC 6455 section 5.5.1).

## Not here

- **The server does not hand over a connection yet.** `server` writes every answer with `Content-Length` or as a bodyless 1xx and then reads the next request, so a `101` ends up in the request loop. The second half of #274 gives the handler a way to take over the stream after the `101`; until then `accept` can be tested but not served.
- No extension: no `permessage-deflate` (RSV1 is an error), no fragmentation or multiplexing extensions.
- No client: the handshake is the server's side, and the encoder does not mask. A `Decoder` with `Role::Client` exists for the tests and for a future client.
- No clock: pings on a timer, a peer that never answers our close, and a handshake or read timeout are the caller's. The RFC asks for a TCP close after the closing handshake (section 7.1.1); the caller does it.
- No streaming of a message to the application: a message is held until its last fragment (up to `max_message`). A streaming API would return pieces of a message instead of the whole.
- No HTTP/2 (RFC 8441) and no `wss`: TLS is not in this stack yet. A handshake whose request target is an absolute URI (section 4.2.1 allows it) is already refused as malformed by `http`, which takes only the origin form.
- No proof: these are `.rs` files for now, like the other crates.

## Tests

The tests in `src/tests/` check each claim in the modules' docs. The RFC's own examples (sections 1.3, 4.2.2 and 5.7, with errata 3150 and 3432 applied), the events of a conversation in every split position and a byte at a time, random streams in random splits against the limits, and every code from 0 to 65535 are among them. `autobahn.rs` is the groups of the [Autobahn test suite](https://github.com/crossbario/autobahn-testsuite) that a codec with no socket can answer (1 framing, 2 ping and pong, 3 and 4 reserved bits and opcodes, 5 fragmentation, 6 UTF-8, 7 closing, 9 and 10 limits), run against an echo server made of `Connection`. Groups 8, 12 and 13 are not covered.

```sh
stack/test.sh ws
```
