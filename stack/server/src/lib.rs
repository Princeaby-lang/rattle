//! `server`: the I/O half of the Rattle back end. See issue #69 (B1).
//!
//! Owns: the socket. It reads one request, routes it with `http::router`,
//! calls the handler and writes the response, one request per connection.
//! Everything it decides is in the pure `http` crate; what stays here is
//! trusted I/O, kept small so it is easy to read.
//!
//! The properties it keeps, tested in `tests.rs`: a refused head gets its
//! status (400, 431, 501, 505) and the handler never runs; a body larger
//! than `MAX_BODY` gets 413 before it is read; an unknown path gets 404 and
//! a known path with another method gets 405 with `Allow`; a handler that
//! panics gets 500 and the server keeps serving; past `MAX_CONNECTIONS`
//! open at once, a new connection gets 503 at once.

use http::request::{parse, Parsed, Refused, Request};
use http::response::Response;
use http::router::{Found, Router};
use std::io::{self, Read, Write};
use std::net::TcpListener;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::Duration;

/// The largest body a request may carry.
pub const MAX_BODY: usize = 1024 * 1024;
/// How many connections may be open at once.
pub const MAX_CONNECTIONS: usize = 256;
/// How long a slow client may take to send or read.
pub const TIMEOUT: Duration = Duration::from_secs(10);

/// What a handler is given.
pub struct Call<'a> {
    pub request: &'a Request,
    /// The `:name` parts of the route, decoded.
    pub params: Vec<(String, String)>,
    pub body: &'a [u8],
}

impl Call<'_> {
    pub fn param(&self, name: &str) -> Option<&str> {
        self.params.iter().find(|(n, _)| n == name).map(|(_, v)| v.as_str())
    }
}

pub type Handler = Box<dyn Fn(&Call) -> Response + Send + Sync>;

/// Serves `router` on `listener` until accepting fails, one thread per
/// connection.
pub fn serve(listener: TcpListener, router: Router<Handler>) -> io::Result<()> {
    let router = Arc::new(router);
    let open = Arc::new(AtomicUsize::new(0));
    for stream in listener.incoming() {
        let mut stream = stream?;
        stream.set_read_timeout(Some(TIMEOUT))?;
        stream.set_write_timeout(Some(TIMEOUT))?;
        if open.fetch_add(1, Ordering::SeqCst) >= MAX_CONNECTIONS {
            open.fetch_sub(1, Ordering::SeqCst);
            let _ = stream.write_all(&closing(Response::text(503, "busy")).to_bytes());
            continue;
        }
        let (router, open) = (Arc::clone(&router), Arc::clone(&open));
        std::thread::spawn(move || {
            // A client that hangs up early is its own problem, not ours.
            let _ = handle(&mut stream, &router);
            open.fetch_sub(1, Ordering::SeqCst);
        });
    }
    Ok(())
}

/// Reads one request from `stream`, answers it, and returns.
pub fn handle(stream: &mut (impl Read + Write), router: &Router<Handler>) -> io::Result<()> {
    let response = answer(stream, router)?;
    stream.write_all(&closing(response).to_bytes())?;
    stream.flush()
}

fn answer(stream: &mut impl Read, router: &Router<Handler>) -> io::Result<Response> {
    let mut buffer = Vec::new();
    let mut chunk = [0u8; 4096];
    let (request, used) = loop {
        match parse(&buffer) {
            Ok(Parsed::Done(request, used)) => break (request, used),
            Ok(Parsed::Incomplete) => {}
            Err(refused) => return Ok(refusal(refused)),
        }
        let n = stream.read(&mut chunk)?;
        if n == 0 {
            return Ok(Response::text(400, "the request ended early"));
        }
        buffer.extend_from_slice(&chunk[..n]);
    };
    let length = request.body_length().expect("parse checked it");
    if length > MAX_BODY {
        return Ok(Response::text(413, "body too large"));
    }
    let (found, params) = match router.find(&request.method, &request.path) {
        Found::Route(handler, params) => (handler, params),
        Found::NotFound => return Ok(Response::text(404, "not found")),
        Found::NotAllowed(methods) => {
            let allow = methods.join(", ");
            return Ok(Response::text(405, "method not allowed").header("Allow", &allow).expect("tokens"));
        }
    };
    let mut body = buffer.split_off(used);
    body.truncate(length);
    while body.len() < length {
        let n = stream.read(&mut chunk[..(length - body.len()).min(4096)])?;
        if n == 0 {
            return Ok(Response::text(400, "the body ended early"));
        }
        body.extend_from_slice(&chunk[..n]);
    }
    let call = Call { request: &request, params, body: &body };
    Ok(catch_unwind(AssertUnwindSafe(|| found(&call)))
        .unwrap_or_else(|_| Response::text(500, "internal server error")))
}

fn refusal(refused: Refused) -> Response {
    match refused {
        Refused::Malformed => Response::text(400, "bad request"),
        Refused::TooLarge => Response::text(431, "request head too large"),
        Refused::Unsupported => Response::text(501, "transfer-encoding is not supported"),
        Refused::Version => Response::text(505, "use HTTP/1.1"),
    }
}

fn closing(response: Response) -> Response {
    response.header("Connection", "close").expect("valid header")
}

#[cfg(test)]
mod tests;
