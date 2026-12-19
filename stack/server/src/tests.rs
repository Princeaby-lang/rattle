//! The properties the crate doc claims: each answer through `handle` on an
//! in-memory stream, and the whole server over a real loopback socket.

use crate::{handle, serve, Call, Handler, MAX_BODY, MAX_CONNECTIONS};
use http::response::Response;
use http::router::Router;
use std::io::{Cursor, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

/// An in-memory connection: reads from `input` at most `step` bytes at a
/// time, collects what is written.
struct Pipe {
    step: usize,
    input: Cursor<Vec<u8>>,
    output: Vec<u8>,
}

impl Read for Pipe {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        let n = buf.len().min(self.step);
        self.input.read(&mut buf[..n])
    }
}

impl Write for Pipe {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        self.output.write(buf)
    }
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

fn router(calls: Arc<AtomicUsize>) -> Router<Handler> {
    let counted = Arc::clone(&calls);
    Router::new()
        .route("POST", "/echo/:name", Box::new(move |call: &Call| {
            counted.fetch_add(1, Ordering::SeqCst);
            let text = format!("{} {}", call.param("name").unwrap(), String::from_utf8_lossy(call.body));
            Response::text(200, &text)
        }) as Handler)
        .route("GET", "/panic", Box::new(|_: &Call| -> Response { panic!("handler bug") }) as Handler)
}

/// Answers `request` twice: arriving a byte at a time, the worst a socket
/// can do, and all at once, so bytes past the head arrive with it. Both
/// answers must be the same.
fn exchange(router: &Router<Handler>, request: &[u8]) -> String {
    let answers: Vec<String> = [1, usize::MAX]
        .into_iter()
        .map(|step| {
            let mut pipe = Pipe { step, input: Cursor::new(request.to_vec()), output: Vec::new() };
            handle(&mut pipe, router).unwrap();
            String::from_utf8(pipe.output).unwrap()
        })
        .collect();
    assert_eq!(answers[0], answers[1], "{}", String::from_utf8_lossy(request));
    answers[0].clone()
}

fn status(response: &str) -> &str {
    &response[9..12]
}

#[test]
fn a_routed_request_reaches_its_handler_with_body_and_params() {
    let calls = Arc::new(AtomicUsize::new(0));
    let router = router(Arc::clone(&calls));
    let out = exchange(&router, b"POST /echo/a%20b HTTP/1.1\r\nContent-Length: 5\r\n\r\nhelloEXTRA");
    assert!(out.starts_with("HTTP/1.1 200 OK\r\n"), "{out}");
    assert!(out.contains("Connection: close\r\n"));
    assert!(out.ends_with("\r\n\r\na b hello"), "{out}");
    assert_eq!(calls.load(Ordering::SeqCst), 2);
}

#[test]
fn refused_requests_get_their_status_and_never_reach_a_handler() {
    let calls = Arc::new(AtomicUsize::new(0));
    let router = router(Arc::clone(&calls));
    let big = format!("POST /echo/x HTTP/1.1\r\nContent-Length: {}\r\n\r\n", MAX_BODY + 1);
    let long = format!("POST /echo/x HTTP/1.1\r\nX: {}\r\n\r\n", "y".repeat(20_000));
    let cases: [(&[u8], &str); 9] = [
        (b"POST /echo/x HTTP/1.1\r\nbad header\r\n\r\n", "400"),
        (long.as_bytes(), "431"),
        (b"POST /echo/x HTTP/1.1\r\nTransfer-Encoding: chunked\r\n\r\n", "501"),
        (b"POST /echo/x HTTP/3.0\r\n\r\n", "505"),
        (big.as_bytes(), "413"),
        (b"POST /nope HTTP/1.1\r\n\r\n", "404"),
        (b"GET /echo/x HTTP/1.1\r\n\r\n", "405"),
        (b"POST /echo/x HTTP/1.1\r\nContent-Length: 9\r\n\r\nshort", "400"),
        (b"POST /echo/x HTTP/1.1\r\n", "400"),
    ];
    for (request, want) in cases {
        let out = exchange(&router, request);
        assert_eq!(status(&out), want, "{}", String::from_utf8_lossy(request));
    }
    assert!(exchange(&router, b"GET /echo/x HTTP/1.1\r\n\r\n").contains("Allow: POST\r\n"));
    assert_eq!(calls.load(Ordering::SeqCst), 0);
}

#[test]
fn a_panicking_handler_gets_500() {
    let router = router(Arc::new(AtomicUsize::new(0)));
    let hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(|_| {}));
    let out = exchange(&router, b"GET /panic HTTP/1.1\r\n\r\n");
    std::panic::set_hook(hook);
    assert_eq!(status(&out), "500");
}

#[test]
fn the_server_answers_over_a_real_socket_and_survives_a_panic() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap();
    let calls = Arc::new(AtomicUsize::new(0));
    let router = router(Arc::clone(&calls));
    std::thread::spawn(move || serve(listener, router));
    let ask = |request: &str| {
        let mut stream = TcpStream::connect(address).unwrap();
        stream.write_all(request.as_bytes()).unwrap();
        let mut out = String::new();
        stream.read_to_string(&mut out).unwrap();
        out
    };
    assert_eq!(status(&ask("GET /panic HTTP/1.1\r\n\r\n")), "500");
    let out = ask("POST /echo/z HTTP/1.1\r\nContent-Length: 2\r\n\r\nhi");
    assert!(out.ends_with("z hi"), "{out}");
    assert_eq!(calls.load(Ordering::SeqCst), 1);
    // Many at once, under the connection limit, all answered.
    let threads: Vec<_> = (0..MAX_CONNECTIONS / 8)
        .map(|i| {
            std::thread::spawn(move || {
                let mut stream = TcpStream::connect(address).unwrap();
                write!(stream, "POST /echo/{i} HTTP/1.1\r\nContent-Length: 1\r\n\r\n.").unwrap();
                let mut out = String::new();
                stream.read_to_string(&mut out).unwrap();
                out.ends_with(&format!("{i} ."))
            })
        })
        .collect();
    assert!(threads.into_iter().all(|t| t.join().unwrap()));
}

#[test]
fn past_the_connection_limit_a_new_connection_gets_503() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap();
    std::thread::spawn(move || serve(listener, router(Arc::new(AtomicUsize::new(0)))));
    // Hold every slot open with a request that never finishes.
    let held: Vec<TcpStream> = (0..MAX_CONNECTIONS)
        .map(|_| {
            let mut stream = TcpStream::connect(address).unwrap();
            stream.write_all(b"POST /echo/x HTTP/1.1\r\n").unwrap();
            stream
        })
        .collect();
    let mut extra = TcpStream::connect(address).unwrap();
    let mut out = String::new();
    extra.read_to_string(&mut out).unwrap();
    assert_eq!(status(&out), "503", "{out}");
    drop(held);
}
