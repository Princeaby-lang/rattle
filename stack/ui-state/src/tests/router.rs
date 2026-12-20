use crate::router::{BadLink, History, Location, Route, href};
use ui::element::Element;

#[path = "../../browser/pages.rs"]
mod pages;
use pages::Page;

#[test]
fn routes_round_trip_and_history_visits_three_pages() {
    for (page, path) in [
        (Page::Home, "/"),
        (Page::Post(42), "/blog/42"),
        (Page::NewTag, "/tags/new"),
        (
            Page::Tag("a/雪 +?#%".into()),
            "/tags/a%2F%E9%9B%AA%20%2B%3F%23%25",
        ),
    ] {
        assert_eq!(href(&page).unwrap(), path);
        assert_eq!(Location::<Page>::parse(path), Location::Page(page));
    }

    let mut history = History::new("/");
    assert!(!history.back());
    history.push(Page::Post(42)).unwrap();
    history.push(Page::Tag("rust".into())).unwrap();
    assert_eq!(history.current().view(), Element::text("Tag rust"));
    assert!(history.back());
    assert_eq!(history.current().view(), Element::text("Post 42"));
    assert!(history.back());
    assert_eq!(history.current().view(), Element::text("Home"));
    assert!(history.forward());
    assert_eq!(history.current().view(), Element::text("Post 42"));
    assert!(history.forward());
    assert_eq!(history.current().view(), Element::text("Tag rust"));
    assert!(!history.forward());
}

#[test]
fn a_new_branch_replaces_only_the_forward_entries() {
    let mut history = History::new("/missing");
    history.push(Page::Home).unwrap();
    history.push(Page::Post(1)).unwrap();
    history.push(Page::Post(2)).unwrap();
    assert!(history.back() && history.back());
    history.push(Page::NewTag).unwrap();
    assert!(!history.forward());
    assert_eq!(history.current(), &Location::Page(Page::NewTag));
    assert!(history.back() && history.back());
    assert_eq!(history.current().view(), Element::text("Missing /missing"));
}

#[test]
fn a_shadowed_or_unrepresentable_link_does_not_change_history() {
    let mut history = History::new("/");
    history.push(Page::Post(1)).unwrap();
    history.back();
    for name in ["new", "", ".", ".."] {
        assert_eq!(history.push(Page::Tag(name.into())), Err(BadLink));
    }
    assert_eq!(history.current(), &Location::Page(Page::Home));
    assert!(history.forward());
    assert_eq!(history.current(), &Location::Page(Page::Post(1)));
}

#[test]
fn bad_paths_do_not_match_and_parameters_decode_once() {
    for path in [
        "blog/4",
        "//blog/4",
        "/blog/not-a-number",
        "/blog/4294967296",
        "/blog/1/more",
        "/tags/",
        "/tags/a/b",
        "/tags/%",
        "/tags/%2",
        "/tags/%+a",
        "/tags/%ff",
        "/tags/%C3%28",
        "/tags/%2E.",
        "/tags/raw\\slash",
    ] {
        assert_eq!(
            Location::<Page>::parse(path),
            Location::NotFound(path.into())
        );
    }
    for path in ["/blog/7?q=7#m", "/blog/7#m"] {
        assert_eq!(Location::<Page>::parse(path), Location::Page(Page::Post(7)));
    }
    assert_eq!(
        Location::<Page>::parse("/tags/%252f+%2f"),
        Location::Page(Page::Tag("%2f+/".into()))
    );
}
