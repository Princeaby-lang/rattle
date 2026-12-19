# http

HTTP/1.1 for the Rattle back end, with no I/O: read a request head from bytes, write a response to bytes, and route a method and path to a handler. The [`server`](../server/README.md) crate owns the socket and calls this one. Tracking: [#69](https://github.com/openrattles/rattle/issues/69).

| Module | What it does |
|---|---|
| `request` | `parse(bytes)` returns the request and how many bytes it used, or tells you to read more. A malformed, oversized or ambiguous head is refused |
| `response` | `Response::text(200, "hi").header(..)?.to_bytes()`. A header that could split the response is refused, and `Content-Length` is always the real one |
| `router` | `Router::new().route("GET", "/users/:id", h)`. `find` returns the handler and its parameters, `NotAllowed` with the methods that path allows, or `NotFound` |

Limits: a head up to 16 KiB and 100 headers. `Transfer-Encoding` is refused (501) and two different `Content-Length`s are refused (400), so a proxy in front of us can never disagree with us about where a body ends.

```sh
stack/test.sh http
```
