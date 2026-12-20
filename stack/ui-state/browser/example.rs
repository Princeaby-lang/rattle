//! A tiny test host. JavaScript copies the browser's pathname into the
//! buffer and reads the resulting text or a link from the same buffer.

use std::cell::RefCell;
use ui::element::Element;
use ui_state::router::{Location, Route, href};

mod pages;
use pages::Page;

thread_local! {
    static BUFFER: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
}

#[unsafe(no_mangle)]
pub extern "C" fn bytes(size: usize) -> *mut u8 {
    BUFFER.with_borrow_mut(|buf| {
        buf.resize(size, 0);
        buf.as_mut_ptr()
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn render() -> usize {
    BUFFER.with_borrow_mut(|buf| {
        let path = std::str::from_utf8(buf).unwrap();
        let Element::Text(text) = Location::<Page>::parse(path).view() else {
            unreachable!("each sample page renders one text node")
        };
        *buf = text.into_bytes();
        buf.len()
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn link(index: u32) -> usize {
    let page = match index {
        0 => Page::Home,
        1 => Page::Post(42),
        _ => Page::Tag("a/雪".into()),
    };
    BUFFER.with_borrow_mut(|buf| {
        *buf = href(&page).unwrap().into_bytes();
        buf.len()
    })
}
