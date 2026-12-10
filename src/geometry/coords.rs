//! The four kinds of index a text view juggles.
//!
//! They are all `usize` under the hood, which is exactly why they got mixed up: a document row
//! was passed where a visual row was meant, a byte offset where a column was meant, and the
//! mistake only showed up as a click landing on the wrong line of a scrolled page. Each kind is
//! a newtype here, so a mix-up is a compile error rather than a bug report.
//!
//! - [`Row`]: a line of the document, counted from the start of the file. What the gutter prints.
//! - [`Visual`]: a line on screen. With soft wrap one row can be several visual lines; folds hide
//!   some. Anything measured in pixels (scroll offset, band, caret block) is in visual lines.
//! - [`Byte`]: an offset into the document's text. What the editor model, selections and search
//!   hits use.
//! - [`Column`]: a character offset within one row. What a caret position or a hit test reports.

macro_rules! index {
    ($name:ident, $what:literal) => {
        #[doc = $what]
        #[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
        pub(crate) struct $name(pub(crate) usize);

        // Every kind carries the same small surface so call sites read alike; `Byte` has no
        // consumer yet, and the shared helpers are only used by the kinds that need them.
        #[allow(dead_code)]
        impl $name {
            pub(crate) const ZERO: Self = Self(0);

            pub(crate) const fn get(self) -> usize {
                self.0
            }

            pub(crate) const fn of(value: usize) -> Self {
                Self(value)
            }

            /// This index moved by `delta`, without going below zero.
            pub(crate) fn saturating_sub(self, delta: usize) -> Self {
                Self(self.0.saturating_sub(delta))
            }

            pub(crate) const fn saturating_add(self, delta: usize) -> Self {
                Self(self.0.saturating_add(delta))
            }
        }

        impl From<usize> for $name {
            fn from(value: usize) -> Self {
                Self(value)
            }
        }

        impl From<$name> for usize {
            fn from(value: $name) -> Self {
                value.0
            }
        }
    };
}

index!(Row, "A line of the document, counted from the start of the file.");
index!(Visual, "A line on screen: a document row, or one chunk of a wrapped row.");
index!(Byte, "An offset into the document's text.");
index!(Column, "A character offset within one row.");

impl std::ops::Add<usize> for Visual {
    type Output = Self;

    fn add(self, delta: usize) -> Self {
        Self(self.0 + delta)
    }
}

impl std::ops::Sub<usize> for Visual {
    type Output = Self;

    fn sub(self, delta: usize) -> Self {
        Self(self.0.saturating_sub(delta))
    }
}

impl std::ops::Sub for Visual {
    type Output = usize;

    fn sub(self, other: Self) -> usize {
        self.0.saturating_sub(other.0)
    }
}

#[cfg(test)]
mod coords_tests {
    use super::*;

    #[test]
    fn each_kind_keeps_its_own_number() {
        let row = Row::of(7);
        let visual = Visual::of(9);
        assert_eq!(row.get(), 7);
        assert_eq!(visual.get(), 9);
        assert_eq!(usize::from(row), 7);
        assert_eq!(Visual::of(3) + 2, Visual::of(5));
        assert_eq!(Visual::of(3) - 5, Visual::of(0));
        assert_eq!(Visual::of(9) - Visual::of(3), 6);
    }
}
