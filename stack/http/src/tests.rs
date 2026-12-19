//! The properties the module docs claim, checked here until they are
//! contracts.

use crate::request::{parse, Parsed, Refused, Request, MAX_HEAD, MAX_HEADERS};
use crate::response::{BadHeader, Response};
use crate::router::{percent_decode, Found, Router};

fn done(input: &str) -> (Request, usize) {
    match parse(input.as_bytes()) {
        Ok(Parsed::Done(request, used)) => (request, used),
        other => panic!("{input:?} gave {other:?}"),
    }
}

#[test]
fn a_complete_head_parses_and_reports_its_length() {
    let input = "GET /users/7?x=1 HTTP/1.1\r\nHost: a\r\nContent-Length:  3 \r\n\r\nabc";
    let (request, used) = done(input);
    assert_eq!(request.method, "GET");
    assert_eq!(request.path, "/users/7");
    assert_eq!(request.query.as_deref(), Some("x=1"));
    assert_eq!(request.version, (1, 1));
    assert_eq!(request.header("content-length"), Some("3"));
    assert_eq!(request.body_length(), Ok(3));
    assert_eq!(&input[used..], "abc");
}

#[test]
fn every_prefix_of_a_head_is_incomplete_never_refused() {
    let input = "POST /a HTTP/1.0\r\nX: y\r\n\r\n";
    for cut in 0..input.len() {
        assert_eq!(parse(&input.as_bytes()[..cut]), Ok(Parsed::Incomplete), "cut at {cut}");
    }
    assert_eq!(done(input).0.version, (1, 0));
}

#[test]
fn malformed_heads_are_refused() {
    let bad = [
        "GET /a\r\n\r\n",                    // no version
        "GET  /a HTTP/1.1\r\n\r\n",          // two spaces
        "GET a HTTP/1.1\r\n\r\n",            // target not a path
        "G(T /a HTTP/1.1\r\n\r\n",           // method not a token
        "GET /a HTTP/1.1\r\nNoColon\r\n\r\n",
        "GET /a HTTP/1.1\r\nBad Name: x\r\n\r\n",
        "GET /a HTTP/1.1\r\nX: a\r\n folded\r\n\r\n",
        "GET /a HTTP/1.1\r\nX: a\u{1}b\r\n\r\n",
        "GET /a HTTP/1.1\r\nContent-Length: -1\r\n\r\n",
        "GET /a HTTP/1.1\r\nContent-Length: 1\r\nContent-Length: 2\r\n\r\n",
        "GET /a FTP/1.1\r\n\r\n",
    ];
    for input in bad {
        assert_eq!(parse(input.as_bytes()), Err(Refused::Malformed), "{input:?}");
    }
    assert_eq!(parse(b"GET /a HTTP/2.0\r\n\r\n"), Err(Refused::Version));
    let chunked = "POST /a HTTP/1.1\r\nTransfer-Encoding: chunked\r\n\r\n";
    assert_eq!(parse(chunked.as_bytes()), Err(Refused::Unsupported));
    // The same length twice is not ambiguous.
    let twice = "POST /a HTTP/1.1\r\nContent-Length: 2\r\ncontent-length: 2\r\n\r\n";
    assert_eq!(done(twice).0.body_length(), Ok(2));
}

#[test]
fn heads_past_the_limits_are_refused_not_cut() {
    let long = format!("GET /a HTTP/1.1\r\nX: {}\r\n\r\n", "y".repeat(MAX_HEAD));
    assert_eq!(parse(long.as_bytes()), Err(Refused::TooLarge));
    let unfinished = "y".repeat(MAX_HEAD);
    assert_eq!(parse(unfinished.as_bytes()), Err(Refused::TooLarge));
    let at_limit = |n: usize| format!("GET /a HTTP/1.1\r\n{}\r\n", "X: y\r\n".repeat(n));
    assert!(matches!(parse(at_limit(MAX_HEADERS).as_bytes()), Ok(Parsed::Done(..))));
    assert_eq!(parse(at_limit(MAX_HEADERS + 1).as_bytes()), Err(Refused::TooLarge));
}

#[test]
fn responses_carry_the_real_length_and_refuse_split_headers() {
    let response = Response::text(200, "hé").header("X-A", "1").unwrap();
    let text = String::from_utf8(response.to_bytes()).unwrap();
    assert_eq!(
        text,
        "HTTP/1.1 200 OK\r\nContent-Type: text/plain; charset=utf-8\r\nX-A: 1\r\nContent-Length: 3\r\n\r\nhé"
    );
    for (name, value) in [("X", "a\r\nSet-Cookie: s=1"), ("X", "a\nb"), ("X\r\nY", "1"), ("", "1"), ("content-length", "9")] {
        assert_eq!(Response::new(200).header(name, value), Err(BadHeader(name.to_string())), "{name:?}");
    }
}

#[test]
fn routes_match_whole_segments_first_route_wins() {
    let router = Router::new()
        .route("GET", "/users/:id", 1)
        .route("GET", "/users/me", 2)
        .route("POST", "/users", 3)
        .route("GET", "/", 4);
    assert_eq!(router.find("GET", "/users/me"), Found::Route(&1, vec![("id".into(), "me".into())]));
    assert_eq!(router.find("GET", "/users/a%20b/"), Found::Route(&1, vec![("id".into(), "a b".into())]));
    assert_eq!(router.find("GET", "/"), Found::Route(&4, vec![]));
    assert_eq!(router.find("GET", "/users/7/posts"), Found::NotFound);
    assert_eq!(router.find("GET", "/usersx/7"), Found::NotFound);
    assert_eq!(router.find("GET", "/users/%zz"), Found::NotFound);
}

#[test]
fn a_path_with_other_methods_lists_them() {
    let router = Router::new()
        .route("GET", "/a/:x", 1)
        .route("PUT", "/a/:x", 2)
        .route("GET", "/a/b", 3)
        .route("DELETE", "/a/:x", 4);
    assert_eq!(router.find("POST", "/a/b"), Found::NotAllowed(vec!["GET".into(), "PUT".into(), "DELETE".into()]));
    assert_eq!(router.find("POST", "/nope"), Found::<i32>::NotFound);
}

#[test]
fn percent_decoding_refuses_broken_escapes() {
    assert_eq!(percent_decode("a%2Fb%c3%A9").as_deref(), Some("a/bé"));
    for bad in ["%", "%4", "%g1", "%ff", "a%+1"] {
        assert_eq!(percent_decode(bad), None, "{bad:?}");
    }
}
