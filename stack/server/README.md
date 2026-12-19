# server

The I/O half of the Rattle back end: a `std::net` server that reads one request per connection, routes it with [`http`](../http/README.md), calls your handler and writes the answer. Every decision lives in the pure `http` crate. What remains here is a small amount of trusted I/O. Tracking: [#69](https://github.com/openrattles/rattle/issues/69).

```rust
use http::{response::Response, router::Router};
use server::{serve, Call, Handler};

let router = Router::new().route("GET", "/hello/:name", Box::new(|call: &Call| {
    Response::text(200, &format!("hello, {}", call.param("name").unwrap()))
}) as Handler);
serve(std::net::TcpListener::bind("127.0.0.1:8080")?, router)?;
```

| Case | Answer |
|---|---|
| Malformed head / head over 16 KiB / chunked body / HTTP 2+ | 400 / 431 / 501 / 505, and the handler never runs |
| Body over 1 MiB | 413, sent before the body is read |
| Unknown path / known path, other method | 404 / 405 with `Allow` |
| Handler panics | 500, and the server keeps serving |
| More than 256 connections open | 503 straight away |
| Client slower than 10 s | Connection closed |

Each case has a test, run over an in-memory pipe (a byte at a time and all at once) and over a real loopback socket.

```sh
stack/test.sh server
```
