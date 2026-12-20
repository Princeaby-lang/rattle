use super::*;
use ui::element::Node;
use ui_state::runtime::Outbox;

#[test]
fn the_first_frame_keeps_text_separate_from_markup_and_keys() {
    let child = Node::new("input").unwrap().key("local");
    let parent = Node::new("label")
        .unwrap()
        .attr("title", "Go \"Δ\"")
        .unwrap()
        .child(Element::text("<b>\n"))
        .unwrap()
        .child(Element::node(child))
        .unwrap();
    assert_eq!(
        encode(&tree(&Element::node(parent))),
        r#"["label",{"title":"Go \"Δ\""},["<b>\n",["input",{},[]]]]"#
    );
}

#[test]
fn frames_preserve_the_paths_and_arguments_of_each_patch() {
    let path = vec![2, 0];
    let changes = [
        Patch::Replace {
            path: vec![],
            with: Element::text("a"),
        },
        Patch::SetText {
            path: path.clone(),
            text: "abc".into(),
        },
        Patch::SetAttrs {
            path: vec![2],
            attrs: vec![("id".into(), "a".into())],
        },
        Patch::Insert {
            path: path.clone(),
            index: 3,
            child: Element::text("abc"),
        },
        Patch::Remove {
            path: path.clone(),
            index: 4,
        },
        Patch::Move {
            path,
            from: 3,
            to: 2,
        },
    ];
    let actual: Vec<_> = changes
        .iter()
        .map(|change| encode(&patch(change)))
        .collect();
    assert_eq!(
        actual,
        [
            r#"["replace",[],"a"]"#,
            r#"["text",[2,0],"abc"]"#,
            r#"["attrs",[2],{"id":"a"}]"#,
            r#"["insert",[2,0],3,"abc"]"#,
            r#"["remove",[2,0],4]"#,
            r#"["move",[2,0],3,2]"#,
        ]
    );
}

struct Counter;
impl App for Counter {
    type State = usize;
    type Msg = bool;
    fn message(name: &str) -> Option<bool> {
        match name {
            "＋" => Some(false),
            "loop" => Some(true),
            _ => None,
        }
    }

    fn update(count: &mut usize, repeat: bool, outbox: &mut Outbox<bool>) {
        if repeat {
            outbox.send(true);
        } else {
            *count += 1;
        }
    }

    fn view(count: &usize) -> Element {
        Element::node(
            Node::new("button")
                .unwrap()
                .attr("data-on-click", "＋")
                .unwrap()
                .attr("data-on-keydown", "loop")
                .unwrap()
                .child(Element::text(&count.to_string()))
                .unwrap(),
        )
    }
}

fn frame(words: &[u32], text: &[u8]) -> Vec<u8> {
    let mut bytes: Vec<_> = words.iter().flat_map(|word| word.to_le_bytes()).collect();
    bytes.extend_from_slice(text);
    bytes
}

#[test]
fn event_frames_keep_signed_coordinates_and_utf8_payloads() {
    let click = frame(&[0, 2, 7, 1, u32::MAX, 42], &[]);
    assert_eq!(
        event(&click),
        Some((vec![7, 1], Event::Click { x: -1, y: 42 }))
    );
    for end in 0..click.len() {
        assert!(event(&click[..end]).is_none());
    }
    let value = "one\n東京🦊";
    let input = frame(&[1, 0], value.as_bytes());
    assert_eq!(event(&input), Some((vec![], Event::Input { value })));
    assert!(event(&frame(&[1, u32::MAX], &[])).is_none());
    assert!(event(&frame(&[1, 0], &[0xff])).is_none());
    assert!(event(&frame(&[2, 0], b"extra")).is_none());
    assert!(event(&frame(&[4, 0], &[])).is_none());
}

fn dispatch(bytes: &[u8]) -> usize {
    ui_bytes(bytes.len());
    PAGE.with_borrow_mut(|slot| slot.as_mut().unwrap().bytes.copy_from_slice(bytes));
    ui_event()
}

#[test]
fn one_event_yields_only_its_own_patches() {
    assert!(start::<Counter>(0) > 0);
    let expected = br#"[false,false,[["text",[0],"1"]]]"#;
    assert_eq!(dispatch(&frame(&[0, 0, 6, 7], &[])), expected.len());
    PAGE.with_borrow(|slot| assert_eq!(slot.as_ref().unwrap().bytes, expected));
    assert_eq!(dispatch(&frame(&[2, 0], &[])), b"[false,false,[]]".len());
    assert_eq!(dispatch(&[0xff]), 0);
    assert_eq!(dispatch(&frame(&[0, 1, 9, 6], &[])), 0);
    assert_eq!(dispatch(&frame(&[1, 1], b"x")), 0);
    assert_eq!(
        dispatch(&frame(&[3, 0], b"Escape")),
        b"[false,false,null]".len()
    );
    ui_stop();
    assert!(ui_bytes(1).is_null());
    assert_eq!(ui_event(), 0);
}

impl hydration::Hydrate for Counter {
    fn save(value: &usize) -> Value {
        string(&format!("<{value}>"))
    }

    fn restore(data: &Value) -> Option<usize> {
        data.as_str()?
            .strip_prefix('<')?
            .strip_suffix('>')?
            .parse()
            .ok()
    }
}

#[test]
fn the_server_snapshot_is_escaped_and_consumed_once() {
    let html = hydration::render::<Counter>(&41);
    assert!(html.starts_with(r#"<div data-ui-state="&quot;&lt;41&gt;&quot;">"#));
    let data = br#""<41>""#;
    hydration::ui_seed(data.len());
    hydration::SEED.with_borrow_mut(|seed| seed.copy_from_slice(data));
    assert!(hydration::resume::<Counter>() > 0);
    assert_eq!(hydration::resume::<Counter>(), 0);
    ui_stop();
}

#[test]
fn malformed_snapshots_do_not_start_an_app() {
    for data in [b"{" as &[u8], b"42", b"\"bad\"", &[0xff]] {
        hydration::ui_seed(data.len());
        hydration::SEED.with_borrow_mut(|seed| seed.copy_from_slice(data));
        assert_eq!(hydration::resume::<Counter>(), 0);
        assert!(ui_bytes(1).is_null());
    }
}
