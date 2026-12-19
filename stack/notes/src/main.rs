//! Runs the notes example: `notes [ADDRESS]`, by default 0.0.0.0:8080 (the
//! port can also come from `PORT`, as container platforms set it).

use std::net::TcpListener;
use std::sync::{Arc, Mutex};

fn main() -> std::io::Result<()> {
    let address = std::env::args().nth(1).unwrap_or_else(|| {
        format!("0.0.0.0:{}", std::env::var("PORT").unwrap_or_else(|_| "8080".into()))
    });
    let listener = TcpListener::bind(&address)?;
    eprintln!("notes: listening on http://{}", listener.local_addr()?);
    server::serve(listener, notes::app(Arc::new(Mutex::new(Vec::new()))))
}
