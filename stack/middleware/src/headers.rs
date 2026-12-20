//! Changing a response's headers. `Response` can only add a header, so
//! removing one means building the response again, with its status, body or
//! pieces and framing kept.

use http::response::Response;

/// `response` with its headers replaced by `edit(headers)`.
pub fn rebuild(mut response: Response, edit: impl FnOnce(Vec<(String, String)>) -> Vec<(String, String)>) -> Response {
    let headers = edit(response.headers().to_vec());
    let status = response.status;
    let mut out = if response.is_streamed() {
        let chunked = response.is_chunked();
        let streamed = Response::streaming(status, std::iter::from_fn(move || response.next_piece()));
        if chunked { streamed } else { streamed.until_close() }
    } else {
        let mut plain = Response::new(status);
        plain.body = std::mem::take(&mut response.body);
        plain
    };
    for (name, value) in headers {
        out = out.header(&name, &value).expect("it was a valid header already");
    }
    out
}

/// Says the answer depends on request header `name` (RFC 9110 section 12.5.5),
/// unless a `Vary` already names it, or is `*`.
pub fn vary(response: Response, name: &str) -> Response {
    let listed = response
        .headers()
        .iter()
        .filter(|(n, _)| n.eq_ignore_ascii_case("vary"))
        .any(|(_, v)| v.split(',').map(str::trim).any(|item| item == "*" || item.eq_ignore_ascii_case(name)));
    if listed { response } else { response.header("Vary", name).expect("a valid header") }
}

/// The values of every header called `name`, ignoring case, each split at commas
/// (a list field may be sent as one line or as many, RFC 9110 section 5.3).
pub fn list<'a>(headers: &'a [(String, String)], name: &str) -> Vec<&'a str> {
    headers
        .iter()
        .filter(|(n, _)| n.eq_ignore_ascii_case(name))
        .flat_map(|(_, v)| v.split(','))
        .map(|item| item.trim_matches(|c| c == ' ' || c == '\t'))
        .filter(|item| !item.is_empty())
        .collect()
}
