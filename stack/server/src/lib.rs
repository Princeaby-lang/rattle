//! `server`: the I/O half of the Rattle back end. See issue #69 (B1).
//!
//! Owns: the socket. It reads a request, routes it with `http::router`,
//! calls the handler and writes the response, and does so again while the
//! connection may be kept (RFC 9112 section 9.3). What HTTP decides is in
//! the pure `http` crate; what stays here is trusted I/O, kept small so it
//! is easy to read.
//!
//! The properties it keeps, tested in `tests.rs`: a refused head gets its
//! status (400, 431, 501, 505) and the handler never runs; a body larger
//! than `MAX_BODY` gets 413 before it is read (a chunked one, as soon as it
//! passes it), and a chunked body is decoded in full, with its trailers
//! dropped, before the handler runs; an unknown path gets 404 and
//! a known path with another method gets 405 with `Allow`; a handler that
//! panics gets 500 and the server keeps serving; past `MAX_CONNECTIONS`
//! open at once, a new connection gets 503 at once; an HTTP/1.1 connection
//! serves up to `MAX_REQUESTS` requests, one after the other, and answers
//! pipelined ones in order; it closes, and says `Connection: close`, after
//! `Connection: close` or HTTP/1.0, after a refused request, a request
//! whose body was not read in full, a panic, the last allowed request or
//! `TIMEOUT` of silence, so no body is ever parsed as the next request;
//! `HEAD` is answered as `GET` without the body. A streamed response
//! (`Response::streaming`) is written piece by piece, chunked for HTTP/1.1
//! and until the connection closes for HTTP/1.0, with no body for `HEAD`,
//! 204 and 304; if a piece fails (an error or a panic) no end is written and
//! the connection closes, so the body is cut, never complete. A streamed
//! response of known length (`Response::streaming_sized`) is written as it
//! is, and exactly that long: pieces that end short of the length, or would
//! run past it, cut the body and close the connection, so the client sees
//! a short body (or none) against its `Content-Length`, never a wrong one.
//!
//! `Server` adds a clean stop (issue #279). `Stopper::stop(deadline)`, from
//! any thread, refuses new connections from then on (the listener is
//! closed), closes a connection that is waiting for a request within
//! `IDLE_TICK`, finishes a request in hand and answers it with
//! `Connection: close` (pipelined requests behind it are not started), and
//! cuts off what is still open at `deadline`, saying how many in its
//! `Report`. `serve` returns after that. How it wakes `accept`: a connection
//! to the listener's own address (loopback for 0.0.0.0 and ::). That fails
//! only when nothing can connect there, and `Report::woken` says so. A full
//! connection limit does not matter, the stop is checked before the limit.
//! One case is lost on purpose: a request still in transit at the very
//! moment of the stop may be dropped, as if it had come a moment later.

use http::chunked::{self, Decoder};
use http::request::{parse, Framing, Parsed, Refused, Request};
use http::response::{Response, LAST_CHUNK};
use http::router::{Found, Router};
use std::io::{self, ErrorKind, Read, Write};
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, Shutdown as How, SocketAddr, TcpListener, TcpStream};
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Condvar, Mutex, MutexGuard};
use std::time::{Duration, Instant};

/// The largest body a request may carry.
pub const MAX_BODY: usize = 1024 * 1024;
/// How many connections may be open at once.
pub const MAX_CONNECTIONS: usize = 256;
/// How many requests one connection may carry before it is closed.
pub const MAX_REQUESTS: usize = 100;
/// How long a slow client may take to send or read, and how long a kept
/// connection may sit idle between requests.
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

/// How often a connection that waits for a new request looks at whether the
/// server is stopping. This is the longest an idle connection outlives a stop.
const IDLE_TICK: Duration = Duration::from_millis(50);
/// How long `Stopper::stop` tries to reach the listener, and how long it then
/// waits for the accept loop to end if it could not.
const WAKE_TIMEOUT: Duration = Duration::from_secs(5);

/// What `Stopper::stop` found.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Report {
    /// Connections that were still open at the deadline and were cut off.
    pub cut_off: usize,
    /// The accept loop ended. False only when `stop` could not connect to the
    /// listener, so the loop waits for the next connection from anyone.
    pub woken: bool,
}

struct State {
    /// Connections open now; also what `MAX_CONNECTIONS` limits.
    open: usize,
    /// The accept loop still owns the listener.
    accepting: bool,
    next: u64,
    /// Each open connection, shared with its thread, to cut it off at a
    /// deadline. One socket, so no second file descriptor per connection.
    conns: Vec<(u64, Arc<TcpStream>)>,
    /// Set when `stop` is done, which is when `serve` may return.
    report: Option<Report>,
}

struct Shared {
    stopping: AtomicBool,
    state: Mutex<State>,
    changed: Condvar,
    /// Where `stop` connects to wake `accept`.
    wake: Vec<SocketAddr>,
}

impl Shared {
    fn state(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    fn stopping(&self) -> bool {
        self.stopping.load(Ordering::SeqCst)
    }
}

/// A listener ready to serve. Take a `Stopper` from it before `serve`, and
/// give that to whatever decides when to stop (a signal thread, a test).
pub struct Server {
    listener: TcpListener,
    shared: Arc<Shared>,
}

/// Asks a running `Server` to stop. Clone it and use it from any thread.
#[derive(Clone)]
pub struct Stopper(Arc<Shared>);

impl Server {
    pub fn new(listener: TcpListener) -> io::Result<Server> {
        let local = listener.local_addr()?;
        // A listener on 0.0.0.0 or :: has no address to connect to; its own
        // machine is reached by loopback.
        let wake = match local.ip() {
            ip if !ip.is_unspecified() => vec![local],
            IpAddr::V4(_) => vec![SocketAddr::new(Ipv4Addr::LOCALHOST.into(), local.port())],
            IpAddr::V6(_) => vec![
                SocketAddr::new(Ipv6Addr::LOCALHOST.into(), local.port()),
                SocketAddr::new(Ipv4Addr::LOCALHOST.into(), local.port()),
            ],
        };
        let state = State { open: 0, accepting: true, next: 0, conns: Vec::new(), report: None };
        let shared = Shared { stopping: AtomicBool::new(false), state: Mutex::new(state), changed: Condvar::new(), wake };
        Ok(Server { listener, shared: Arc::new(shared) })
    }

    pub fn stopper(&self) -> Stopper {
        Stopper(Arc::clone(&self.shared))
    }

    /// Serves `router` until accepting fails (that error is returned at
    /// once), or until `Stopper::stop` has finished (then `Ok`). One thread
    /// per connection.
    pub fn serve(self, router: Router<Handler>) -> io::Result<()> {
        let Server { listener, shared } = self;
        let router = Arc::new(router);
        let result = accept_loop(&listener, &router, &shared);
        // Close the listener before telling anyone: from here on a new
        // connection is refused by the system, not left in its queue.
        drop(listener);
        shared.state().accepting = false;
        shared.changed.notify_all();
        result?;
        let mut state = shared.state();
        while state.report.is_none() {
            state = shared.changed.wait(state).unwrap_or_else(|poisoned| poisoned.into_inner());
        }
        Ok(())
    }
}

fn accept_loop(listener: &TcpListener, router: &Arc<Router<Handler>>, shared: &Arc<Shared>) -> io::Result<()> {
    for stream in listener.incoming() {
        let mut stream = stream?;
        stream.set_read_timeout(Some(TIMEOUT))?;
        stream.set_write_timeout(Some(TIMEOUT))?;
        // Counted under the lock that `stop` also takes, after it has set the
        // flag: a connection is either refused here or counted before `stop`
        // looks, never missed in between.
        let mut state = shared.state();
        if shared.stopping() {
            drop(state);
            // This is `stop`'s own wake-up, or a client that came too late.
            let _ = stream.write_all(&closing(Response::text(503, "shutting down")).to_bytes());
            return Ok(());
        }
        if state.open >= MAX_CONNECTIONS {
            drop(state);
            let _ = stream.write_all(&closing(Response::text(503, "busy")).to_bytes());
            continue;
        }
        let stream = Arc::new(stream);
        let cut = Arc::clone(&stream);
        let id = state.next;
        state.next += 1;
        state.open += 1;
        state.conns.push((id, cut));
        drop(state);
        let (router, shared) = (Arc::clone(router), Arc::clone(shared));
        std::thread::spawn(move || {
            let set_timeout = |wait| {
                let _ = stream.set_read_timeout(Some(wait));
            };
            // A client that hangs up early is its own problem, not ours.
            let life = Life { stopping: &shared.stopping, set_timeout: Some(&set_timeout) };
            let _ = run(&mut &*stream, &router, &life);
            let mut state = shared.state();
            state.open -= 1;
            state.conns.retain(|(n, _)| *n != id);
            drop(state);
            shared.changed.notify_all();
        });
    }
    Ok(())
}

impl Stopper {
    /// True once `stop` was called. A handler may look at it, for instance to
    /// fail a readiness check.
    pub fn is_stopping(&self) -> bool {
        self.0.stopping()
    }

    /// Stops the server and waits up to `deadline` for it to finish.
    ///
    /// New connections are refused from now on. A connection waiting for its
    /// next request is closed within `IDLE_TICK`: it looks at the flag, since
    /// Windows can't wake a blocked read from another thread. A request being
    /// read or answered is finished, and its answer says `Connection: close`.
    /// What is still open when `deadline` ends is cut off, and counted. The
    /// handlers of cut-off connections may still run to their end: when the
    /// program must not wait for them, it exits after `serve` returns.
    ///
    /// Calling it again, from any thread, is harmless.
    pub fn stop(&self, deadline: Duration) -> Report {
        let shared = &*self.0;
        // A deadline past what the clock can hold is none.
        let until = Instant::now().checked_add(deadline);
        // The flag first, then the wake-up: the connection that wakes
        // `accept` must find the flag set.
        shared.stopping.store(true, Ordering::SeqCst);
        let accepting = shared.state().accepting;
        let reached = accepting && shared.wake.iter().any(|address| TcpStream::connect_timeout(address, WAKE_TIMEOUT).is_ok());
        // Not reached can also mean that a client came first: it ended the
        // loop, and the listener is closed. The loop says so in a moment.
        let patience = Instant::now() + WAKE_TIMEOUT;
        let mut state = shared.state();
        while state.accepting || state.open > 0 {
            let now = Instant::now();
            let mut left = until.map_or(Duration::from_secs(3600), |until| until.saturating_duration_since(now));
            if state.open == 0 && !reached {
                left = left.min(patience.saturating_duration_since(now));
            }
            if left.is_zero() {
                break;
            }
            state = shared.changed.wait_timeout(state, left).unwrap_or_else(|poisoned| poisoned.into_inner()).0;
        }
        let woken = reached || !state.accepting;
        let cut_off = state.open;
        for (_, stream) in &state.conns {
            let _ = stream.shutdown(How::Both);
        }
        let report = *state.report.get_or_insert(Report { cut_off, woken });
        drop(state);
        shared.changed.notify_all();
        report
    }
}

/// Serves `router` on `listener` until accepting fails, one thread per
/// connection. A program that wants to stop it cleanly uses `Server`.
pub fn serve(listener: TcpListener, router: Router<Handler>) -> io::Result<()> {
    Server::new(listener)?.serve(router)
}

/// What a connection needs to know about the server around it.
struct Life<'a> {
    stopping: &'a AtomicBool,
    /// Sets the read timeout of the socket. None for a stream that is not
    /// one, or whose owner set its own timeout: then there is no ticking.
    set_timeout: Option<&'a dyn Fn(Duration)>,
}

/// Answers the requests on `stream`, one after the other, until one of them
/// closes the connection or the client stops.
pub fn handle(stream: &mut (impl Read + Write), router: &Router<Handler>) -> io::Result<()> {
    let never = AtomicBool::new(false);
    run(stream, router, &Life { stopping: &never, set_timeout: None })
}

fn run(stream: &mut (impl Read + Write), router: &Router<Handler>, life: &Life) -> io::Result<()> {
    // Bytes read past the end of the last request: the start of the next.
    let mut buffer = Vec::new();
    for served in 1..=MAX_REQUESTS {
        let Some(answer) = answer(stream, router, &mut buffer, life)? else { return Ok(()) };
        // A stop closes the connection after the request in hand; pipelined
        // requests behind it are not answered (RFC 9112 section 9.3.2: the
        // client may send them again).
        let keep = answer.keep && served < MAX_REQUESTS && !life.stopping.load(Ordering::SeqCst);
        let response = if keep { answer.response } else { closing(answer.response) };
        if response.is_streamed() {
            // Cut short: the client has what it has, and no more may follow it.
            if !send_streamed(stream, &response, answer.head)? || !keep {
                return Ok(());
            }
            continue;
        }
        stream.write_all(&if answer.head { response.to_head_bytes() } else { response.to_bytes() })?;
        stream.flush()?;
        if !keep {
            return Ok(());
        }
    }
    Ok(())
}

struct Answer {
    response: Response,
    /// The request was `HEAD`: send the head only.
    head: bool,
    /// The request ended exactly where `buffer` now starts, and nobody asked
    /// to close: the connection may carry another.
    keep: bool,
}

/// Reads one request, leaving what follows it in `buffer`. None when the
/// client left, or sat idle, between requests.
fn answer(stream: &mut impl Read, router: &Router<Handler>, buffer: &mut Vec<u8>, life: &Life) -> io::Result<Option<Answer>> {
    let end = |response| Ok(Some(Answer { response, head: false, keep: false }));
    let mut chunk = [0u8; 4096];
    // Waiting for the first byte of a request: look up every `IDLE_TICK`.
    let idle_since = Instant::now();
    let mut ticking = buffer.is_empty() && life.set_timeout.is_some();
    if let (true, Some(set)) = (ticking, life.set_timeout) {
        set(IDLE_TICK);
    }
    let (request, used) = loop {
        match parse(buffer) {
            Ok(Parsed::Done(request, used)) => break (request, used),
            Ok(Parsed::Incomplete) => {}
            Err(refused) => return end(refusal(refused)),
        }
        let n = match stream.read(&mut chunk) {
            Ok(n) => n,
            Err(e) if buffer.is_empty() && matches!(e.kind(), ErrorKind::TimedOut | ErrorKind::WouldBlock) => {
                if ticking && !life.stopping.load(Ordering::SeqCst) && idle_since.elapsed() < TIMEOUT {
                    continue;
                }
                0
            }
            Err(e) => return Err(e),
        };
        if n == 0 && buffer.is_empty() {
            return Ok(None);
        }
        if n == 0 {
            return end(Response::text(400, "the request ended early"));
        }
        buffer.extend_from_slice(&chunk[..n]);
        if let (true, Some(set)) = (ticking, life.set_timeout) {
            // A request has begun: the slow-client timeout applies, and a stop
            // waits for it.
            set(TIMEOUT);
            ticking = false;
        }
    };
    *buffer = buffer.split_off(used);
    let framing = request.framing().expect("parse checked it");
    let length = if let Framing::Length(n) = framing { n } else { 0 };
    // Past this line the body counts as unread, so each early answer below
    // keeps the connection only when there is no body to leave behind.
    let keep = framing == Framing::Length(0) && !request.wants_close();
    let head = request.method == "HEAD";
    let answer = |response| Ok(Some(Answer { response, head, keep }));
    if length > MAX_BODY {
        return Ok(Some(Answer { response: Response::text(413, "body too large"), head, keep: false }));
    }
    let method = if head { "GET" } else { request.method.as_str() };
    let (found, params) = match router.find(method, &request.path) {
        Found::Route(handler, params) => (handler, params),
        Found::NotFound => return answer(Response::text(404, "not found")),
        Found::NotAllowed(methods) => {
            let allow = methods.join(", ");
            return answer(Response::text(405, "method not allowed").header("Allow", &allow).expect("tokens"));
        }
    };
    let body = if framing == Framing::Chunked {
        match read_chunked(stream, buffer)? {
            Ok(body) => body,
            Err(response) => return end(response),
        }
    } else {
        let mut body = std::mem::take(buffer);
        *buffer = if body.len() > length { body.split_off(length) } else { Vec::new() };
        while body.len() < length {
            let n = stream.read(&mut chunk[..(length - body.len()).min(4096)])?;
            if n == 0 {
                return end(Response::text(400, "the body ended early"));
            }
            body.extend_from_slice(&chunk[..n]);
        }
        body
    };
    let call = Call { request: &request, params, body: &body };
    match catch_unwind(AssertUnwindSafe(|| found(&call))) {
        Ok(response) => {
            // HTTP/1.0 has no chunks: a streamed body there ends with the connection.
            let response = if request.version == (1, 0) { response.until_close() } else { response };
            Ok(Some(Answer { response, head, keep: !request.wants_close() }))
        }
        Err(_) => end(Response::text(500, "internal server error")),
    }
}

/// Reads a chunked body, leaving what follows it in `buffer`. The answer to
/// send instead when it is refused, too large or ends early.
fn read_chunked(stream: &mut impl Read, buffer: &mut Vec<u8>) -> io::Result<Result<Vec<u8>, Response>> {
    let mut decoder = Decoder::new(chunked::Limits::new(MAX_BODY));
    let mut chunk = [0u8; 4096];
    loop {
        match decoder.feed(buffer) {
            Ok(used) => buffer.drain(..used),
            Err(chunked::Error::Malformed) => return Ok(Err(Response::text(400, "bad chunked body"))),
            Err(chunked::Error::BodyTooLarge) => return Ok(Err(Response::text(413, "body too large"))),
            Err(chunked::Error::LineTooLong) => return Ok(Err(Response::text(431, "chunk line or trailers too large"))),
        };
        if decoder.is_done() {
            return Ok(Ok(decoder.into_body()));
        }
        let n = stream.read(&mut chunk)?;
        if n == 0 {
            return Ok(Err(Response::text(400, "the body ended early")));
        }
        buffer.extend_from_slice(&chunk[..n]);
    }
}

/// The next piece of a streamed body; a panic in the producer is an error.
fn pull(response: &Response) -> Option<io::Result<Vec<u8>>> {
    catch_unwind(AssertUnwindSafe(|| response.next_piece())).unwrap_or_else(|_| Some(Err(io::Error::other("a piece panicked"))))
}

/// Writes a streamed response. False when it was cut short or refused. The
/// first piece is read before the head is written, so that its failure is
/// a clean 500, not a 200 that stops.
fn send_streamed(stream: &mut impl Write, response: &Response, head: bool) -> io::Result<bool> {
    let has_body = !head && response.has_body();
    let mut next = if has_body { Some(pull(response)) } else { None };
    if let Some(Some(Err(_))) = next {
        stream.write_all(&closing(Response::text(500, "internal server error")).to_bytes())?;
        stream.flush()?;
        return Ok(false);
    }
    stream.write_all(&response.to_head_bytes())?;
    stream.flush()?;
    if !has_body {
        return Ok(true);
    }
    let promised = response.promised_length();
    let mut sent: u64 = 0;
    loop {
        match next.take().unwrap_or_else(|| pull(response)) {
            Some(Ok(piece)) => {
                sent += piece.len() as u64;
                if promised.is_some_and(|promised| sent > promised) {
                    return Ok(false);
                }
                let bytes = if response.is_chunked() { http::response::chunk(&piece) } else { piece };
                if !bytes.is_empty() {
                    stream.write_all(&bytes)?;
                    stream.flush()?;
                }
            }
            None => {
                if promised.is_some_and(|promised| sent < promised) {
                    return Ok(false);
                }
                if response.is_chunked() {
                    stream.write_all(LAST_CHUNK)?;
                    stream.flush()?;
                }
                return Ok(true);
            }
            Some(Err(_)) => return Ok(false),
        }
    }
}

fn refusal(refused: Refused) -> Response {
    match refused {
        Refused::Malformed => Response::text(400, "bad request"),
        Refused::TooLarge => Response::text(431, "request head too large"),
        Refused::Unsupported => Response::text(501, "that transfer coding is not supported"),
        Refused::Version => Response::text(505, "use HTTP/1.1"),
    }
}

fn closing(response: Response) -> Response {
    response.header("Connection", "close").expect("valid header")
}

#[cfg(test)]
mod tests;
