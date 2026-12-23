// SPDX-FileCopyrightText: 2025 RAprogramm <andrey.rozanov.vl@gmail.com>
// SPDX-License-Identifier: MIT

use inventory::collect;

/// Represents a single routable page.
#[derive(Copy, Clone)]
pub struct Page {
    /// URL path this page is mounted at.
    pub path:    &'static str,
    /// Callback rendering the page when its path is matched.
    pub handler: fn()
}

collect!(Page);

/// Returns iterator over registered pages.
#[must_use]
pub const fn iter() -> inventory::iter<Page> {
    inventory::iter::<Page>
}

#[cfg(test)]
mod tests {
    use super::{Page, iter};

    fn index() {}

    inventory::submit! {
        Page {
            path: "/listed",
            handler: index
        }
    }

    #[test]
    fn iter_lists_every_registered_page() {
        let mut paths = Vec::new();
        for page in iter() {
            (page.handler)();
            paths.push(page.path);
        }
        assert!(paths.contains(&"/listed"), "unexpected pages: {paths:?}");
    }
}
