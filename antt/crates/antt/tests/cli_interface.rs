// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! `antt interface`, and the commands that check a file over what it wrote.

mod common;

use serde_json::json;
use std::path::Path;
use std::process::Command;

fn antt(rot: &Path, args: &[&str]) -> (Option<i32>, String) {
    let out = Command::new(common::antt_program())
        .args(args)
        .current_dir(rot)
        .env("ANTT_CACHE_DIR", rot.join("cache"))
        .output()
        .expect("run antt");
    let said = [out.stdout, out.stderr].concat();
    (out.status.code(), String::from_utf8_lossy(&said).into())
}

/// A folder that goes when this is dropped.
struct Rom(std::path::PathBuf);

impl Rom {
    fn new(test: &str) -> Rom {
        let rot = std::env::temp_dir().join(format!("antt-{test}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&rot);
        Rom(rot)
    }

    fn write(&self, file: &str, text: impl AsRef<[u8]>) {
        let at = self.0.join(file);
        std::fs::create_dir_all(at.parent().expect("a folder")).expect("made");
        std::fs::write(at, text).expect("written");
    }

    #[track_caller]
    fn is(&self, args: &[&str], code: i32, words: &str) {
        let (ended, said) = antt(&self.0, args);
        assert!(
            ended == Some(code) && said.contains(words),
            "{args:?}: {said}"
        );
    }

    /// The library `name` in the folder `at`, over the interfaces of the folders `over`, each mounted at its first letter.
    fn library(&self, at: &str, name: &str, over: &[&str], text: &str) {
        let mounts = over
            .iter()
            .map(|it| format!(r#""{}": "../{it}.iantt""#, &it[..1]));
        let mounts = Vec::from_iter(mounts).join(", ");
        let project = format!(r#"{{"name": "{name}", "mounts": {{{mounts}}}}}"#);
        self.write(&format!("{at}/antt-project.json"), project);
        self.write(&format!("{at}/src/Lib.antt"), text);
    }

    fn step(&self, at: &str, name: &str, over: &[&str], text: &str) {
        self.library(at, name, over, text);
        self.is(&["interface", at, &format!("{at}.iantt")], 0, "");
    }

    /// `top` is accepted on trust, and fares so under the records of `steps`.
    #[track_caller]
    fn links(&self, steps: &[&str], code: i32, words: &str) {
        self.is(&["check", "--interfaces", "top"], 0, "not rechecked");
        let _ = std::fs::remove_dir_all(self.0.join("records"));
        for it in steps {
            let record = std::fs::read(self.0.join(format!("{it}.iantt.record")));
            self.write(&format!("records/{it}"), record.expect("written"));
        }
        self.is(&["check", "--recheck-links", "records", "top"], code, words);
    }
}

const UNIT: &str = "pub T : Type 0\nT = Unit {0}\n\npub mk : T\nunfolding T\nmk = tt\n";
const EMPTY: &str = "pub T : Type 0\nT = ⊥\n\npub out : T → ⊥\nunfolding T\nout x = x\n";

/// A file is copied over another in place, and has its old end yet. No linked check goes by what was judged over it.
#[test]
fn a_linked_check_goes_by_nothing_that_was_judged_on_trust() {
    let rom = Rom::new("half-copied");
    let state = |t: &str, g: &str| {
        rom.library("t", "t", &[], "pub mod A\npub mod N\npub mod Z\n");
        let types = "abbrev pub E : Type 0\nE = ⊥\n\nabbrev pub U : Type 0\nU = Unit {0}\n";
        let n = format!("{types}\nunfoldable pub T : Type 0\nT = {t}\n");
        let uses = format!("from t.N use T, {t}\n\n");
        rom.write("t/src/N.antt", n);
        let a = format!("{uses}pub f : T → {t}\nunfolding T\nf x = x\n");
        rom.write("t/src/A.antt", a);
        let z = format!("{uses}pub g : {g}\nunfolding T\ng = tt\n");
        rom.write("t/src/Z.antt", z);
        rom.is(&["interface", "t", "t.iantt"], 0, "");
        std::fs::read(rom.0.join("t.iantt")).expect("written")
    };
    let (other, whole) = (state("E", "Unit {0}"), state("U", "T"));
    let part_of_n = |it: &[u8]| {
        let head = it.windows(15).position(|it| it == b"--@ module t.N\n")?;
        it[..head].windows(4).rposition(|it| it == b"\x03t.N")
    };
    let copied = part_of_n(&whole).expect("it is there");
    assert_eq!(part_of_n(&other), Some(copied));
    let bom = "pub bom : ⊥\nbom = t.A.f t.Z.g\n";
    rom.library("top", "top", &["t"], bom);
    let torn = [&other[..copied], &whole[copied..]].concat();
    rom.write("t.iantt", torn);
    rom.is(&["check", "--interfaces", "top"], 0, "");
    rom.write("t.iantt", whole);
    let record = std::fs::read(rom.0.join("t.iantt.record"));
    rom.write("records/t", record.expect("written"));
    rom.is(&["check", "--recheck-links", "records", "top"], 1, "");
}

#[test]
fn no_interface_is_written_over_a_source() {
    let rom = Rom::new("over-a-source");
    rom.library("a", "a", &[], UNIT);
    for file in ["a/src/Lib.antt", "a/antt-project.json"] {
        rom.is(
            &["interface", "a", file],
            2,
            "no interface is written over it",
        );
    }
    rom.is(&["check", "a"], 0, "");
    rom.write("a/src/Lib.antt", "pub mod Prim\n");
    rom.is(
        &["interface", "a", "a.iantt"],
        1,
        "no interface was written",
    );
}

/// `d.T` is a path into `d` if the text may name that library, also while its rot file cannot be had. Else it is the opened field's.
#[test]
fn no_field_is_read_for_a_library_whose_rot_cannot_be_had() {
    let rom = Rom::new("no-rot");
    let records = "record In : Type 1 where\n  T : Type 0\n\nrecord Out : Type 1 where\n  d : In\n  no : d.T → ⊥\n\n";
    let star = "record X : Type 1 where\n  p : Out\n  open p use *\n  v : d.T\n\nout : X → ⊥\nout x = x.p.no x.v\n";
    let stop = "`d.T`: module `d`";
    rom.library("d", "d", &[], UNIT);
    rom.library("q", "q", &[], &format!("{records}{star}"));
    rom.is(&["check", "q/src"], 0, "");
    let project = r#"{"name": "q", "mounts": {"d": "../d"}}"#;
    rom.write("q/antt-project.json", project);
    rom.is(&["check", "q/src"], 1, "TypeMismatch");
    rom.write("top/src/Lib.antt", "use q\n");
    let project = r#"{"name": "top", "mounts": {"q": "../q"}}"#;
    rom.write("top/antt-project.json", project);
    let rot = rom.0.join("d/src/Lib.antt");
    let stops = || {
        rom.is(&["check", "q/src"], 1, stop);
        rom.is(&["check", "--no-cache", "q/src/Lib.antt"], 1, "`(d).T`");
        rom.is(&["interface", "q", "q.iantt"], 1, "no interface");
        for asks in [
            &["type"][..],
            &["nf"],
            &["print"],
            &["print", "--standalone"],
        ] {
            for of in [["q/src/Lib.antt", "out"], ["top/src/Lib.antt", "q.out"]] {
                assert_ne!(antt(&rom.0, &[asks, &of].concat()).0, Some(0));
            }
        }
    };
    rom.write("d/src/Lib.antt", b"-- caf\xe9\n");
    stops();
    std::fs::remove_file(&rot).expect("removed");
    stops();
    std::os::unix::fs::symlink("nowhere", &rot).expect("linked");
    stops();
    std::fs::remove_dir_all(rom.0.join("d/src")).expect("removed");
    stops();
    rom.write(
        "q/src/Lib.antt",
        format!("{records}{star}\nbad : ⊥\nbad = tt\n"),
    );
    stops();
    // (a nearer name hides the library, which is then not asked for)
    let local = "U : In → Type 0\nU d = d.T\n";
    rom.write("q/src/Lib.antt", format!("{records}{local}"));
    rom.is(&["check", "q/src"], 0, "");
    let probe = "record X : Type 1 where\n  p : Out\n  open p use *\n  v : {! d.T !}\n";
    rom.write("q/src/Lib.antt", format!("{records}{probe}"));
    assert!(!antt(&rom.0, &["check", "q/src"]).1.contains(stop));
    rom.write("q/src/Lib.antt", format!("{records}{star}"));
    rom.write("d/src/Lib.antt", UNIT);
    rom.is(&["check", "q/src"], 1, "TypeMismatch");
    // (a limit cuts short the reading that finds the paths, so that `d` is not fetched)
    let [from, to] = ["(", ")"].map(|it| it.repeat(600_000));
    let deep = format!("{records}{star}\nZ : Type 1\nZ = {from}Type 0{to}\n");
    // (or an error that stops the file does)
    let stopped = format!("{records}{star}\naxiom zz : In\nunfolding out\n");
    let plain = "pub out : Type 1\nout = Type 0\n\naxiom zz : ⊥\nunfolding out\n";
    for text in [deep, stopped, plain.into()] {
        rom.write("q/src/Lib.antt", text);
        for [file, name] in [["q/src/Lib.antt", "out"], ["top/src/Lib.antt", "q.out"]] {
            assert_ne!(antt(&rom.0, &["type", file, name]).0, Some(0));
        }
        assert!(!antt(&rom.0, &["check", "q/src"]).1.contains("(d).T"));
    }
    rom.is(&["type", "q/src/Lib.antt", "out"], 1, "no answer for `out`");
}

/// ⊥ follows from steps over two libraries of one name, or from two steps that lean on each other. The link refuses both, and passes one build.
#[test]
fn the_link_refuses_what_is_not_one_build() {
    let rom = Rom::new("link");
    rom.step("q1", "q", &[], UNIT);
    rom.step("q2", "q", &[], EMPTY);
    rom.step("a", "a", &["q1"], "pub mk : q.T\nmk = q.mk\n");
    rom.step("b", "b", &["q2"], "pub out : q.T → ⊥\nout = q.out\n");
    rom.library(
        "top",
        "top",
        &["a"],
        "y : Unit {0}\ny = let x = a.mk in tt\n",
    );
    rom.is(&["check", "top"], 2, "is an interface");
    rom.links(&["q1", "a"], 0, "of one build");
    rom.is(&["check", "--interfaces", "a"], 0, "--no-cache is refused");
    rom.is(
        &["report", "--recheck-links", "records", "top"],
        0,
        "\"linked\": true",
    );
    rom.library("top", "top", &["a", "b"], "bom : ⊥\nbom = b.out a.mk\n");
    rom.links(&["q1", "q2", "a", "b"], 2, "two records for q");
    rom.links(
        &["q2", "a", "b"],
        2,
        "a read an interface that no step wrote",
    );
    rom.links(&["q2", "b"], 2, "no step wrote");
    rom.step("c", "c", &["q2", "a"], "pub mk : q.T\nmk = a.mk\n");
    rom.step("a", "a", &["q2", "c"], "pub mk : q.T\nmk = c.mk\n");
    rom.links(&["q2", "a", "b", "c"], 2, "lies below itself");
}

/// A named block becomes a module with a step of its own, and a step above is not run again. Both states name one sealed body.
#[test]
fn a_block_that_became_a_module_is_not_one_build() {
    let rom = Rom::new("block-to-module");
    rom.step("r", "r", &[], "unfoldable pub g : Unit {0}\ng = tt\n");
    let block = "from r use g\n\npub mod X where\n  abbrev pub T : Type 0\n  unfolding g\n  T = Unit {0}\n\n  pub mk : T\n  unfolding g\n  mk = tt\n";
    rom.step("q1", "q", &["r"], block);
    rom.step("a", "a", &["q1", "r"], "pub mk : q.X.T\nmk = q.X.mk\n");
    let file = "from r use g\n\nabbrev pub T : Type 0\nunfolding g\nT = ⊥\n\npub out : T → ⊥\nunfolding g\nout x = x\n";
    rom.library(
        "q2",
        "q",
        &["r"],
        "pub mod X\n\nkeep : Type 0\nkeep = X.T\n",
    );
    rom.write("q2/src/X/Lib.antt", file);
    rom.is(&["interface", "q2/src/X", "X.iantt"], 0, "");
    std::fs::remove_dir_all(rom.0.join("q2/src/X")).expect("a folder");
    std::fs::copy(rom.0.join("X.iantt"), rom.0.join("q2/src/X.iantt")).expect("written");
    rom.library("top", "top", &[], "bom : ⊥\nbom = q.X.out a.mk\n");
    let mounts = r#"{"a": "../a.iantt", "q": "../q2", "r": "../r.iantt"}"#;
    let project = format!(r#"{{"name": "top", "mounts": {mounts}}}"#);
    rom.write("top/antt-project.json", project);
    rom.is(&["check", "--interfaces", "top"], 1, "one state");
    for it in ["r", "q1", "a", "X"] {
        let record = std::fs::read(rom.0.join(format!("{it}.iantt.record")));
        rom.write(&format!("records/{it}"), record.expect("written"));
    }
    let linked = ["check", "--recheck-links", "records", "top"];
    rom.is(&linked, 2, "two steps checked q.X");
}

/// A module becomes a record, and an older interface names the module: as a part, or as a file that was left lying.
#[test]
fn a_name_has_one_owner_in_a_check() {
    [false, true].into_iter().for_each(module_to_record);
}

fn module_to_record(left_lying: bol) {
    let rom = Rom::new(&format!("module-to-record-{left_lying}"));
    let s = "abbrev pub S : Type 0\nS = q.X.T (record { T = ⊥ })\n";
    let x = "abbrev pub T : record { T : Type 0 } → Type 0\nT r = Unit {0}\n";
    rom.library("q1", "q", &[], "pub mod U\npub mod X\n");
    rom.write("q1/src/X.antt", x);
    rom.write("q1/src/U/Lib.antt", format!("{s}\npub mk : S\nmk = tt\n"));
    let record = "pub mod U\n\npub record X : Type 1 where\n  pub T : Type 0\n";
    rom.library("q2", "q", &[], record);
    rom.write("q2/src/U/Lib.antt", s);
    rom.is(&["interface", "q1/src/U", "U1.iantt"], 0, "");
    rom.is(&["interface", "q2/src/U", "U2.iantt"], 0, "");
    rom.library("q", "q", &[], record);
    if left_lying {
        rom.write("q/src/X.antt", x);
    }
    rom.library("top", "top", &[], "mod M\n");
    let project = r#"{"name": "top", "mounts": {"q": "../q"}}"#;
    rom.write("top/antt-project.json", project);
    let m = "pub v : q.U.S → ⊥\nv x = x\n\nw : Type 1\nw = q.X\n";
    rom.write("top/src/M.antt", m);
    let lies = |it: &str| std::fs::copy(rom.0.join(it), rom.0.join("q/src/U.iantt"));
    lies("U2.iantt").expect("written");
    let check = ["check", "--interfaces", "top/src"];
    rom.is(&check, 0, "");
    lies("U1.iantt").expect("written");
    rom.write("top/src/Lib.antt", "mod M\n\nbom : ⊥\nbom = M.v q.U.mk\n");
    rom.is(&check, 1, "`q` has no child module `X`");
}

/// An older interface carries the axiom of a block that has become a child module. Nothing leads to the child.
#[test]
fn a_part_has_no_items_under_its_child() {
    let rom = Rom::new("block-under-child");
    let allowed = |args: &[&'static str]| [args, &["--allow-axioms", "q.X.ax"]].concat();
    rom.library("q1", "q", &[], "pub mod X where\n  axiom pub ax : ⊥\n");
    rom.library("r", "r", &[], "pub bad : ⊥\nbad = q.X.ax\n");
    let project = r#"{"name": "r", "mounts": {"q": "../q1"}}"#;
    rom.write("r/antt-project.json", project);
    rom.is(&allowed(&["interface", "r", "r.iantt"]), 0, "");
    rom.library("q", "q", &[], "pub mod X\n");
    rom.write("q/src/X.antt", "axiom pub ax : Unit {0}\n");
    rom.is(&allowed(&["interface", "q", "q.iantt"]), 0, "");
    rom.library("top", "top", &["q", "r"], "bom : ⊥\nbom = r.bad\n");
    let check = allowed(&["check", "--interfaces", "top"]);
    rom.is(&check, 1, "as a block or type in it");
}

/// `r` is made over the folder `q1`, and `m` has an axiom about a definition that `r` keeps abstract.
#[test]
fn an_axiom_rests_on_one_state_of_the_texts() {
    let rom = Rom::new("axiom-texts");
    let steps = |these: &[&str]| {
        for it in these {
            let file = format!("{it}.iantt");
            rom.is(&["interface", "--allow-axioms", "m.ax", it, &file], 0, "");
            let record = std::fs::read(rom.0.join(file + ".record"));
            rom.write(&format!("records/{it}"), record.expect("written"));
        }
    };
    let links = |code, words| {
        let flags = ["--allow-axioms", "m.ax", "--recheck-links", "records"];
        rom.is(&[&["check", "top"], &flags[..]].concat(), code, words);
    };
    let u = |is: &str| format!("abbrev pub U : Type 0\nU = {is}\n");
    rom.library("q1", "q", &[], &u("⊥"));
    let r = "pub T : Type 0\nT = q.U\n\npub out : T → ⊥\nunfolding T\nout x = x\n";
    rom.library("r", "r", &[], r);
    let project = r#"{"name": "r", "mounts": {"q": "../q1"}}"#;
    rom.write("r/antt-project.json", project);
    rom.library("m", "m", &["r"], "axiom pub ax : r.T\n");
    rom.library("top", "top", &["m", "r"], "bom : ⊥\nbom = r.out m.ax\n");
    steps(&["r", "m"]);
    links(2, "a text of q that nothing here can confirm");
    rom.library("q", "q", &[], &u("⊥"));
    steps(&["q"]);
    links(0, "of one build");
    rom.library("q", "q", &[], &u("Unit {0}"));
    steps(&["q"]);
    links(2, "r and q did not read the same text");
    let project =
        r#"{"name": "top", "mounts": {"m": "../m.iantt", "r": "../r.iantt", "q": "../q"}}"#;
    rom.write("top/antt-project.json", project);
    links(2, "r and this check did not read the same text");
}

/// The folder `K` has given way to its interface, and the text of `V`, which it read, is then another that can't be read.
#[test]
fn no_record_stands_for_a_text_that_is_there_and_cannot_be_read() {
    let rom = Rom::new("axiom-unread");
    rom.library("q", "q", &[], "pub mod A\npub mod K\npub mod V\n");
    rom.write("q/src/A.antt", "abbrev pub T : Type 0\nT = ⊥\n");
    rom.write("q/src/V.antt", "pub use q.A.{T}\n");
    rom.write("q/src/K/Lib.antt", "use q.V.{T}\n\naxiom pub ax : T\n");
    let allowed = |args: &[&'static str]| [args, &["--allow-axioms", "q.K.ax"]].concat();
    for (it, file) in [("q/src/K", "q/src/K.iantt"), ("q", "q.iantt")] {
        rom.is(&allowed(&["interface", it, file]), 0, "");
        let record = std::fs::read(rom.0.join(format!("{file}.record")));
        rom.write(&format!("records/{}", it.len()), record.expect("written"));
        let _ = std::fs::remove_dir_all(rom.0.join("q/src/K"));
    }
    rom.library("top", "top", &[], "bom : ⊥\nbom = q.K.ax\n");
    let project = r#"{"name": "top", "mounts": {"q": "../q"}}"#;
    rom.write("top/antt-project.json", project);
    let check = allowed(&["check", "--recheck-links", "records", "top/src"]);
    rom.is(&check, 0, "of one build");
    rom.write(
        "q/src/V.antt",
        b"abbrev pub T : Type 0\nT = Unit {0}\n-- \xff\n",
    );
    rom.is(&check, 2, "did not read the same text");
    std::fs::remove_file(rom.0.join("q/src/V.antt")).expect("a file");
    rom.is(&check, 0, "of one build");
    rom.write("q/src/V.antt/x", "");
    rom.is(&check, 2, "did not read the same text");
}

#[test]
fn an_axiom_links_over_nested_steps_whose_folders_are_gone() {
    let rom = Rom::new("axiom-folders");
    rom.library("q", "q", &[], "pub mod K\n\naxiom pub ax : q.K.U.T\n");
    rom.write("q/src/K/Lib.antt", "pub mod U\n\npub k : U.T\nk = U.mk\n");
    rom.write("q/src/K/U/Lib.antt", UNIT);
    for it in ["q/src/K/U", "q/src/K", "q"] {
        let file = format!("{it}.iantt");
        rom.is(&["interface", "--allow-axioms", "q.ax", it, &file], 0, "");
        let record = std::fs::read(rom.0.join(file + ".record"));
        rom.write(&format!("records/{}", it.len()), record.expect("written"));
        std::fs::remove_dir_all(rom.0.join(it)).expect("a folder");
    }
    rom.library("top", "top", &["q"], "x : q.K.U.T\nx = q.ax\n");
    let flags = ["--allow-axioms", "q.ax", "--recheck-links", "records"];
    rom.is(&[&["check", "top"], &flags[..]].concat(), 0, "of one build");
}

#[test]
fn a_path_goes_from_an_interface_into_a_folder() {
    let rom = Rom::new("facade");
    rom.library("q", "q", &[], "pub mod A\npub mod B\n");
    rom.write("q/src/A.antt", "pub mod Z\n");
    rom.write("q/src/A/Z.antt", "pub z : Type 1\nz = Type 0\n");
    rom.write("q/src/B.antt", "pub use q.A\n");
    rom.library("r", "r", &[], "pub use q.B\n");
    rom.library("top", "top", &[], "t : Type 1\nt = r.B.A.Z.z\n");
    for (it, more) in [("r", ""), ("top", r#", "r": "../r.iantt""#)] {
        let project = format!(r#"{{"name": "{it}", "mounts": {{"q": "../q"{more}}}}}"#);
        rom.write(&format!("{it}/antt-project.json"), project);
    }
    rom.is(&["interface", "r", "r.iantt"], 0, "");
    rom.is(&["check", "--interfaces", "top/src"], 0, "");
    // (an interface that no line names is not read)
    rom.write("top/src/Old.iantt", "");
    rom.is(&["check", "--interfaces", "top/src"], 0, "");
}

/// A field that an older interface passes on is spelled like the item of a child that has come since.
#[test]
fn a_parts_row_names_a_module_on_its_lines() {
    let rom = Rom::new("row-home");
    let record = "pub record X : Type 1 where\n  pub T : Type 0\n";
    rom.library("q", "q", &[], record);
    rom.library("f", "f", &[], "pub from q.X use T\n");
    rom.library("top", "top", &[], "v : f.T → ⊥\nv x = x\n");
    for (it, more) in [("f", ""), ("top", r#", "f": "../f.iantt""#)] {
        let project = format!(r#"{{"name": "{it}", "mounts": {{"q": "../q"{more}}}}}"#);
        rom.write(&format!("{it}/antt-project.json"), project);
    }
    rom.is(&["interface", "f", "f.iantt"], 0, "");
    rom.write("q/src/Lib.antt", "mod X\n");
    rom.write("q/src/X.antt", "abbrev T : Type 0\nT = ⊥\n");
    let check = ["check", "--interfaces", "-j", "1", "top"];
    rom.is(&check, 1, "cannot be used");
}

/// The second sort of a block leaves it, and takes up an axiom. `Top` passes the name on from a module whose text does not change.
#[test]
fn a_sort_is_read_under_its_own_name() {
    let rom = Rom::new("second-sort");
    rom.library("q", "q", &[], "pub mod A\npub mod G\npub mod Top\n");
    let both = "mutual\n  pub data Y : Type 0 where\n    y : Y\n\n  pub data X : Type 0 where\n    x : Y → X\n";
    rom.write("q/src/A.antt", both);
    rom.write("q/src/G.antt", "pub from q.A use X\n");
    rom.write("q/src/Top.antt", "pub from q.G use X\n");
    rom.is(&["check", "q"], 0, "");
    let apart = "axiom pub B : Type 0\n\npub data Y : Type 0 where\n  y : Y\n\npub data X : Type 0 where\n  x : B → X\n";
    rom.write("q/src/A.antt", apart);
    let (_, said) = antt(&rom.0, &["report", "q"]);
    let report: serde_json::Value = serde_json::from_str(&said).expect("JSON");
    let (_, cold) = antt(&rom.0, &["report", "--no-cache", "q"]);
    let cold: serde_json::Value = serde_json::from_str(&cold).expect("JSON");
    let verdicts = |it: &serde_json::Value| it.to_string().matches("rejected:user").count();
    assert_eq!(verdicts(&report), verdicts(&cold));
}

/// Two interfaces in a library's tree hold a module in two states.
#[test]
fn a_step_that_cannot_show_a_module_is_refused() {
    let rom = Rom::new("two-states");
    rom.library("q", "q", &[], "pub mod B\nmod U\n");
    rom.write("q/src/B/C.antt", "");
    rom.write("q/src/U/Lib.antt", "pub f : q.B.F → q.B.F\nf x = x\n");
    for (step, body) in [("q/src/U", "Unit {0}"), ("q/src/B", "⊥")] {
        let text = format!("pub mod C\n\npub F : Type 0\nF = {body}\n");
        rom.write("q/src/B/Lib.antt", text);
        rom.is(&["interface", step, &format!("{step}.iantt")], 0, "");
        std::fs::remove_dir_all(rom.0.join(step)).expect("removed");
    }
    rom.is(&["interface", "q", "q.iantt"], 3, "q.B cannot be shown");
}

/// The copies of a module differ, and its own does not list the child that another step passes on.
#[test]
fn each_copy_of_a_module_says_which_children_are_pub() {
    let rom = Rom::new("copies-apart");
    rom.library("q", "q", &[], "pub mod K\npub mod V\n");
    rom.write("q/src/K/U.antt", "pub u : Unit {0}\nu = tt\n");
    let passes = "pub use q.K.U as W\n\npub f : q.K.F → q.K.F\nf x = x\n";
    rom.write("q/src/V/Lib.antt", passes);
    for (step, line, body) in [
        ("q/src/V", "pub mod U\n\n", "Unit {0}"),
        ("q/src/K", "", "⊥"),
    ] {
        let text = format!("{line}pub F : Type 0\nF = {body}\n");
        rom.write("q/src/K/Lib.antt", text);
        rom.is(&["interface", step, &format!("{step}.iantt")], 0, "");
        _ = std::fs::remove_file(rom.0.join("q/src/K/U.antt"));
        std::fs::remove_dir_all(rom.0.join(step)).expect("removed");
    }
    rom.library("top", "top", &[], "t : Unit {0}\nt = q.K.U.u\n");
    let project = r#"{"name": "top", "mounts": {"q": "../q"}}"#;
    rom.write("top/antt-project.json", project);
    rom.is(&["check", "--interfaces", "top"], 1, "is private");
}

/// A child that another library passes on gives way to a second name of another module.
#[test]
fn the_link_holds_the_steps_to_one_tree() {
    let rom = Rom::new("one-tree");
    rom.library("q", "q", &[], "pub mod X\n");
    rom.write("q/src/X.antt", UNIT);
    rom.library("c", "c", &[], "pub use q.X as W\n");
    let project = r#"{"name": "c", "mounts": {"q": "../q"}}"#;
    rom.write("c/antt-project.json", project);
    rom.is(&["interface", "c", "c.iantt"], 0, "");
    rom.library("top", "top", &["c", "q"], "");
    rom.is(&["interface", "q", "q.iantt"], 0, "");
    rom.links(&["c", "q"], 0, "of one build");
    std::fs::rename(rom.0.join("q/src/X.antt"), rom.0.join("q/src/Y.antt")).expect("moved");
    rom.step("q", "q", &[], "pub mod Y\npub use Y as X\n");
    rom.links(&["c", "q"], 2, "`mod` line for q.X");
}

#[test]
fn a_folder_with_a_left_over_interface_gets_none() {
    let rom = Rom::new("left-over");
    rom.library("q", "q", &[], "pub mod K\n");
    rom.write("q/src/K/Lib.antt", "");
    rom.write("q/src/K/Old.iantt", "");
    rom.is(&["interface", "q/src/K", "K.iantt"], 2, "is left over");
    rom.is(&["interface", "q", "q.iantt"], 0, "");
}

/// A field that an older interface passes on is spelled like the item of a child that has come since, and another copy of the part imports the child.
#[test]
fn a_row_binds_in_its_home_alone() {
    let rom = Rom::new("home");
    let over = |at: &str, mounts: &str, text: &str| {
        rom.library(at, at, &[], text);
        let project = format!(r#"{{"name": "{at}", "mounts": {{"q": "../q"{mounts}}}}}"#);
        rom.write(&format!("{at}/antt-project.json"), project);
    };
    let record = "pub record X : Type 1 where\n  pub T : Type 0\n";
    rom.library("q", "q", &[], record);
    over("f", "", "pub from q use X.T\n");
    rom.is(&["interface", "f", "f.iantt"], 0, "");
    rom.library("q", "q", &[], "pub mod X\n");
    let child =
        "abbrev T : record { T : Type 0 } → Type 0\nT r = Unit {0}\n\npub k : Unit {0}\nk = tt\n";
    rom.write("q/src/X.antt", child);
    over("f", "", "abbrev pub b : Unit {0}\nb = q.X.k\n");
    over(
        "g",
        r#", "f": "../f""#,
        "abbrev pub g : Unit {0}\ng = f.b\n",
    );
    rom.is(&["interface", "g", "g.iantt"], 0, "");
    let both = r#", "f": "../f.iantt", "g": "../g.iantt""#;
    let text = "y : f.T (record { T = ⊥ })\ny = tt\n\nw : Unit {0}\nw = g.g\n";
    over("top", both, text);
    rom.is(&["check", "--interfaces", "top"], 1, "cannot be used");
}

/// `g`'s interface was made over an older `q`, where `s` is a private definition. In the current `q`, `s` is a `pub` ruleset.
#[test]
fn a_sets_row_shows_no_older_definition() {
    let rom = Rom::new("set-for-item");
    let k = "abbrev pub k : Unit {0}\nk = ";
    rom.library(
        "q1",
        "q",
        &[],
        &format!("abbrev s : Unit {{0}}\ns = tt\n\n{k}s\n"),
    );
    rom.library("g", "g", &[], "abbrev pub j : Unit {0}\nj = q.k\n");
    let project = r#"{"name": "g", "mounts": {"q": "../q1"}}"#;
    rom.write("g/antt-project.json", project);
    rom.is(&["interface", "g", "g.iantt"], 0, "");
    let now = "pub w : Unit {0}\nw = tt\n\npub ruleset s = (w)\n";
    rom.step("q", "q", &[], now);
    rom.library("top", "top", &["q", "g"], "y : Unit {0}\ny = q.s\n");
    rom.is(&["check", "--interfaces", "top"], 1, "is a `ruleset`");
}

#[test]
fn two_modules_with_one_number_are_refused() {
    let rom = Rom::new("one-number");
    let (a, b) = ("l3a5b930acaf2", "l3ba17b2e4978");
    rom.library("a", a, &[], UNIT);
    rom.library("b", b, &[], UNIT);
    rom.library("top", "top", &[], "use a\nuse b\n");
    let project = r#"{"name": "top", "mounts": {"a": "../a", "b": "../b"}}"#;
    rom.write("top/antt-project.json", project);
    rom.is(&["check", "top"], 2, "give the same number");
}

#[test]
fn no_file_is_written_through_a_link() {
    let rom = Rom::new("through");
    rom.write("kept", "mine");
    for link in ["q.iantt", "q.iantt.record"] {
        std::os::unix::fs::symlink("kept", rom.0.join(link)).expect("a link");
    }
    rom.step("q", "q", &[], UNIT);
    assert_eq!(std::fs::read(rom.0.join("kept")).expect("there"), b"mine");
}

#[test]
fn an_interface_is_the_same_over_a_cache() {
    let rom = Rom::new("warm");
    rom.write("q/src/A.antt", UNIT);
    rom.write("q/src/B.antt", "mod X where\n  pub from q.A use T\n");
    let written = || {
        rom.step("q", "q", &[], "pub mod A\npub mod B\n");
        std::fs::read(rom.0.join("q.iantt")).expect("written")
    };
    assert!(written() == written());
}

#[test]
fn no_library_is_mounted_where_an_interface_has_a_child() {
    let rom = Rom::new("mount-on-a-child");
    rom.write("q/src/W.antt", UNIT);
    rom.step("q", "q", &[], "pub mod W\n");
    rom.library("e", "e", &[], EMPTY);
    rom.library("top", "top", &[], "");
    let project = r#"{"name": "top", "mounts": {"q": "../q.iantt", "q.W": "../e"}}"#;
    rom.write("top/antt-project.json", project);
    rom.is(&["check", "--interfaces", "top"], 1, "declares a child to");
}

#[test]
fn no_library_is_mounted_below_a_text_that_cannot_be_read() {
    let rom = Rom::new("mount-below-unread");
    rom.library("q", "q", &[], "pub mod A\npub mod B\n");
    rom.write("q/src/A/W.antt", UNIT);
    rom.library("e", "e", &[], EMPTY);
    rom.library("top", "top", &[], "x : Type 0\nx = q.A.W.T\n");
    let project = r#"{"name": "top", "mounts": {"q": "../q", "q.A.W": "../e"}}"#;
    rom.write("top/antt-project.json", project);
    let check = ["check", "top/src"];
    rom.write("q/src/A.antt", "pub mod W\n");
    rom.is(&check, 1, "declares a child to");
    rom.write("q/src/A.antt", b"pub mod W\n-- \xff\n");
    rom.is(&check, 1, "mounted on a name of module `q.A`");
    rom.write("q/src/A.antt", "pub use q.B.*\n");
    rom.write("q/src/B.antt", b"pub mod W where\n-- \xff\n");
    rom.is(&check, 1, "mounted on a name of module `q.B`");
    // (a folder on the way need be no module)
    std::fs::remove_file(rom.0.join("q/src/A.antt")).expect("a file");
    rom.is(&check, 0, "");
}

#[test]
fn a_folder_is_written_and_a_file_is_checked_over_it() {
    let rom = Rom::new("interface");
    let (rot, write) = (&rom.0, |file: &str, text: &str| rom.write(file, text));
    let is = |args: &[&str], code: i32, words: &str| rom.is(args, code, words);
    write("l/antt-project.json", r#"{"name": "l", "src": "."}"#);
    write("l/Lib.antt", "pub mod a\npub mod b\n");
    write("l/a/Lib.antt", "pub x : Type 0\nx = Unit {0}\n");
    write("l/b.antt", "y : Type 0\ny = l.a.x\n");
    is(&["interface", "l", "l.iantt"], 0, "");
    is(&["interface", "l/a", "l/a.iantt"], 0, "");
    write("l/a/Lib.antt", "pub x : Type 0\nx = tt\n");
    is(
        &["interface", "l/a", "no.iantt"],
        1,
        "no interface was written",
    );
    assert!(!rot.join("no.iantt").exists());
    std::fs::remove_dir_all(rot.join("l/a")).expect("removed");
    for path in ["l", "l/b.antt"] {
        is(&["check", path], 1, "");
        is(&["check", "--interfaces", path], 0, "not rechecked");
        let no_cache = ["check", "--interfaces", "--no-cache", path];
        is(&no_cache, 2, "is an interface");
    }
    is(
        &["nf", "--interfaces", "l/b.antt", "y"],
        3,
        "was not handed",
    );
    let mount = r#"{"name": "o", "mounts": {"l": "../l.iantt"}}"#;
    write("o/antt-project.json", mount);
    write("o/src/Lib.antt", "use l.b\n");
    is(
        &["check", "--interfaces", "o/src/Lib.antt"],
        0,
        "0 rejected",
    );
    let (_, report) = antt(rot, &["report", "--interfaces", "o"]);
    assert!(!report.contains("\"plugins\""), "{report}");
    write("l/Prim.iantt", "it stands for no module");
    is(&["check", "--interfaces", "l"], 0, "");
    write("l/a.iantt", "antt-interface 0\n");
    let check = ["check", "--interfaces", "l/b.antt"];
    is(&check, 2, "a.iantt: it is no interface");
}

/// `kept` lies below a private module and nothing passes it on, but a `pub` signature names it.
#[test]
fn an_interface_is_printed_part_by_part() {
    let rom = Rom::new("printed");
    rom.write("l/antt-project.json", r#"{"name": "l", "src": "."}"#);
    rom.write(
        "l/Lib.antt",
        "mod own\n{-\npub from l.own use kept\n-}\npub from l.own use D, d, rs\n\npub f : l.own.kept → D\nf _ = D.d\n",
    );
    rom.write(
        "l/own.antt",
        "pub data D : Type 0 where\n  d : D\n\nabbrev U : Type 0\nU = Unit {0}\n\nabbrev pub kept : Type 0\nkept = U\n\npub unused : D\nunused = d\n\npub ruleset rs = kept\n",
    );
    rom.is(&["interface", "l", "l.iantt"], 0, "");
    let (ended, said) = antt(&rom.0, &["print", "--json", "l.iantt"]);
    assert_eq!(ended, Some(0), "{said}");
    let lines = said.lines().map(|it| {
        let it: serde_json::Value = serde_json::from_str(it).expect("JSON");
        ["rot", "module", "part", "holds", "names"].map(|key| it[key].clone())
    });
    let held = |name, kind, public| json!({"name": name, "kind": kind, "pub": public});
    let named =
        |spelling, name| json!({"spelling": spelling, "name": name, "pub": true, "module": false});
    assert_eq!(
        json!(Vec::from_iter(lines)),
        json!([
            [
                "l",
                "l",
                0,
                [held("f", "definition", true)],
                [
                    named("D", "l.own.D"),
                    named("f", "l.f"),
                    named("rs", "l.own.rs")
                ]
            ],
            [
                "l",
                "l.own",
                1,
                [
                    held("D", "data", true),
                    held("U", "definition", false),
                    held("kept", "definition", true),
                    held("rs", "ruleset", true)
                ],
                []
            ],
        ])
    );
    rom.is(&["print", "l.iantt"], 2, "as JSON only");
    let mut bytes = std::fs::read(rom.0.join("l.iantt")).expect("written");
    bytes[40] ^= 1;
    rom.write("l.iantt", bytes);
    rom.is(
        &["print", "--json", "l.iantt"],
        2,
        "\"refused\":\"the interface is damaged",
    );
}

/// The interface of `l.b` has a part of `l.a.m`, so `l.a` is not at hand either.
#[test]
fn a_module_that_no_interface_includes_is_refused_in_plain_words() {
    let rom = Rom::new("partless");
    rom.write("l/antt-project.json", r#"{"name": "l", "src": "."}"#);
    rom.write("l/Lib.antt", "pub mod a\npub mod b\npub mod top\n");
    rom.write("l/a.antt", "pub mod m\n");
    rom.write("l/a/m.antt", "pub data N : Type 0 where\n  z : N\n");
    rom.write("l/b/Lib.antt", "pub k : l.a.m.N\nk = l.a.m.z\n");
    rom.write("l/top.antt", "use l.a\n");
    rom.is(&["interface", "l/b", "l/b.iantt"], 0, "");
    std::fs::remove_dir_all(rom.0.join("l/b")).expect("removed");
    std::fs::remove_file(rom.0.join("l/a.antt")).expect("removed");
    let check = ["check", "--interfaces", "l/top.antt"];
    rom.is(&check, 1, "module `l.a`: no interface includes it");
}

#[test]
fn a_shared_normal_form_names_what_an_interface_shows() {
    let rom = Rom::new("nf-shared");
    rom.step(
        "l",
        "l",
        &[],
        "pub data N : Type 0 where\n  z : N\n  s : N → N\n",
    );
    rom.library(
        "top",
        "top",
        &["l"],
        "from l use N, z, s\n\nabbrev c : N\nc = s z\n",
    );
    let nf = ["nf", "--shared", "--interfaces", "top/src/Lib.antt", "c"];
    rom.is(&nf, 0, "c = s z");
}
