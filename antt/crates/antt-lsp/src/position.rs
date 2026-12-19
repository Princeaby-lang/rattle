// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! Byte offsets ↔ the protocol's positions (zero-based line, UTF-16 code-unit column).

use serde_json::{Value, json};
use std::sync::OnceLock;

/// Byte spacing between lazy UTF-16 checkpoints on long lines.
const MARK_STEP: usize = 1024;

/// Cached line starts and lazy UTF-16 checkpoints for one document text.
pub struct LineStarts {
    /// Byte offset of the first character of each line (line 0 starts at 0).
    starts: Vec<usize>,
    /// For each line, `(byte_offset, utf16_col)` checkpoints computed lazily on first use.
    marks: OnceLock<Vec<Vec<(usize, u32)>>>,
}

impl LineStarts {
    pub fn new(text: &str) -> LineStarts {
        let mut starts = vec![0];
        for (i, b) in text.bytes().enumerate() {
            if b == b'\n' {
                starts.push(i + 1);
            }
        }
        LineStarts {
            starts,
            marks: OnceLock::new(),
        }
    }

    fn marks_for(&self, text: &str, line: usize) -> &[(usize, u32)] {
        let all = self.marks.get_or_init(|| {
            (0..self.starts.len())
                .map(|l| {
                    let start = self.starts[l];
                    let end = self.starts.get(l + 1).map_or(text.len(), |&e| e);
                    if end - start < MARK_STEP {
                        return Vec::new();
                    }
                    let mut line_marks = Vec::new();
                    let mut units = 0u32;
                    let mut next = MARK_STEP;
                    for (i, c) in text[start..end].char_indices() {
                        if c == '\n' {
                            break;
                        }
                        if i >= next {
                            line_marks.push((start + i, units));
                            next = i + MARK_STEP;
                        }
                        units += c.len_utf16() as u32;
                    }
                    line_marks
                })
                .collect()
        });
        &all[line]
    }
}

/// Line starts of one text, for converting both ways.
pub struct LineIndex<'a> {
    text: &'a str,
    /// Borrowed cached line starts when available.
    cached: Option<&'a LineStarts>,
    /// Owned line starts when constructed via [`LineIndex::new`].
    owned: Option<LineStarts>,
}

impl<'a> LineIndex<'a> {
    pub fn new(text: &'a str) -> LineIndex<'a> {
        LineIndex {
            text,
            cached: None,
            owned: Some(LineStarts::new(text)),
        }
    }

    pub fn with_starts(text: &'a str, starts: &'a LineStarts) -> LineIndex<'a> {
        LineIndex {
            text,
            cached: Some(starts),
            owned: None,
        }
    }

    fn starts_ref(&self) -> &LineStarts {
        self.cached
            .or(self.owned.as_ref())
            .expect("LineIndex holds cached or owned LineStarts")
    }

    /// The line a byte offset is on (clamped into the text).
    pub fn line_of(&self, offset: usize) -> usize {
        let offset = offset.min(self.text.len());
        match self.starts_ref().starts.binary_search(&offset) {
            Ok(l) => l,
            Err(l) => l - 1,
        }
    }

    /// (line, UTF-16 column) of a byte offset (clamped into the text; an offset inside a
    /// multi-byte character counts as that character's start).
    pub fn position(&self, offset: usize) -> (u32, u32) {
        let mut offset = offset.min(self.text.len());
        while !self.text.is_char_boundary(offset) {
            offset -= 1;
        }
        let line = self.line_of(offset);
        let ls = self.starts_ref();
        let line_start = ls.starts[line];
        let (from, mut col) = if offset - line_start >= MARK_STEP {
            let marks = ls.marks_for(self.text, line);
            let pos = marks.partition_point(|&(b, _)| b <= offset);
            if pos > 0 { marks[pos - 1] } else { (line_start, 0) }
        } else {
            (line_start, 0)
        };
        col += self.text[from..offset]
            .chars()
            .map(char::len_utf16)
            .sum::<usize>() as u32;
        (line as u32, col)
    }

    pub fn position_json(&self, offset: usize) -> Value {
        let (line, character) = self.position(offset);
        json!({"line": line, "character": character})
    }

    pub fn range_json(&self, start: usize, end: usize) -> Value {
        json!({"start": self.position_json(start), "end": self.position_json(end)})
    }

    /// The byte offset of a protocol position (clamped to the line's end).
    pub fn offset(&self, line: u32, character: u32) -> usize {
        let line = line as usize;
        let ls = self.starts_ref();
        if line >= ls.starts.len() {
            return self.text.len();
        }
        let start = ls.starts[line];
        let end = ls.starts.get(line + 1).map_or(self.text.len(), |&e| e);
        let (from, mut units) = if end - start >= MARK_STEP {
            let marks = ls.marks_for(self.text, line);
            let pos = marks.partition_point(|&(_, u)| u <= character);
            if pos > 0 { marks[pos - 1] } else { (start, 0) }
        } else {
            (start, 0)
        };
        for (i, c) in self.text[from..end].char_indices() {
            if units >= character || c == '\n' {
                return from + i;
            }
            units += c.len_utf16() as u32;
        }
        end
    }

    /// The byte range of line `line`, without its newline.
    pub fn line_span(&self, line: usize) -> (usize, usize) {
        let ls = self.starts_ref();
        let start = ls.starts[line];
        let mut end = ls.starts.get(line + 1).map_or(self.text.len(), |&e| e);
        let b = self.text.as_bytes();
        if end > start && b[end - 1] == b'\n' {
            end -= 1;
        }
        if end > start && b[end - 1] == b'\r' {
            end -= 1;
        }
        (start, end)
    }
}
