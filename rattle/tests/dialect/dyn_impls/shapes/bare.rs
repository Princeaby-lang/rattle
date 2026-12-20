// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: LicenseRef-MITNC-1.0

trait A {}

impl dyn A {
    fn by_value(self) {}

    fn in_bound<T: From<Self>>(&self) {}
}
