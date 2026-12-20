// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: LicenseRef-MITNC-1.0

#[derive(Default)]
pub struct Text(String);

impl Text {
    pub fn push(&mut self, more: &str) {
        self.0.push_str(more)
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}
