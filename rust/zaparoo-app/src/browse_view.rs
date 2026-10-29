// Zaparoo Frontend
// Copyright (c) 2026 Wizzo Pty Ltd and the Zaparoo Project contributors.
// SPDX-License-Identifier: LicenseRef-PolyForm-Noncommercial-1.0.0

//! The browse views a Systems or Games surface can be set to, and the
//! persisted tokens they travel as.
//!
//! A view is a profile, not a set of dimensions: the three grid sizes pick a
//! [`GridDensity`] and the shape solver in `sizing` turns it into
//! integer-pixel cells for the scene. Medium is the established grid and the
//! default, so a state written before the sizes existed (`grid`, or no value
//! at all) keeps its presentation.

use crate::sizing::GridDensity;

/// A browse surface's selected view.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum BrowseView {
    GridSmall,
    #[default]
    GridMedium,
    GridLarge,
    /// A list with a detail pane beside it.
    DetailedList,
    /// A list of names alone.
    TextList,
}

/// Every view, in the order the picker offers them.
pub const ALL: &[BrowseView] = &[
    BrowseView::GridSmall,
    BrowseView::GridMedium,
    BrowseView::GridLarge,
    BrowseView::DetailedList,
    BrowseView::TextList,
];

impl BrowseView {
    /// The view for a persisted token. The pre-sizes `grid` token is Grid -
    /// Medium; anything unrecognized falls back to the default view.
    pub fn from_token(token: &str) -> Self {
        match token.trim() {
            "grid-small" => Self::GridSmall,
            "grid-large" => Self::GridLarge,
            "list" => Self::DetailedList,
            "list-only" => Self::TextList,
            _ => Self::GridMedium,
        }
    }

    /// The token this view is persisted as.
    pub fn token(self) -> &'static str {
        match self {
            Self::GridSmall => "grid-small",
            Self::GridMedium => "grid-medium",
            Self::GridLarge => "grid-large",
            Self::DetailedList => "list",
            Self::TextList => "list-only",
        }
    }

    /// The grid density, for the grid views.
    pub fn density(self) -> Option<GridDensity> {
        match self {
            Self::GridSmall => Some(GridDensity::Small),
            Self::GridMedium => Some(GridDensity::Medium),
            Self::GridLarge => Some(GridDensity::Large),
            Self::DetailedList | Self::TextList => None,
        }
    }

    /// The density the sizing rules read. A list view leaves the grid it was
    /// switched from at Medium, which is what a later grid selection and the
    /// Hub-adjacent geometry expect.
    pub fn grid_density(self) -> GridDensity {
        self.density().unwrap_or_default()
    }

    pub fn is_list(self) -> bool {
        matches!(self, Self::DetailedList | Self::TextList)
    }

    pub fn is_text_list(self) -> bool {
        self == Self::TextList
    }
}

/// The persisted token for any stored value, normalized: the legacy `grid`
/// becomes `grid-medium`, an unknown value becomes the default.
pub fn normalized_token(token: &str) -> &'static str {
    BrowseView::from_token(token).token()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn legacy_grid_is_grid_medium() {
        assert_eq!(BrowseView::from_token("grid"), BrowseView::GridMedium);
        assert_eq!(normalized_token("grid"), "grid-medium");
    }

    #[test]
    fn missing_or_unknown_values_default_to_grid_medium() {
        assert_eq!(BrowseView::default(), BrowseView::GridMedium);
        assert_eq!(BrowseView::from_token(""), BrowseView::GridMedium);
        assert_eq!(BrowseView::from_token("nonsense"), BrowseView::GridMedium);
    }

    #[test]
    fn every_view_round_trips_through_its_token() {
        for &view in ALL {
            assert_eq!(BrowseView::from_token(view.token()), view);
        }
    }

    #[test]
    fn list_tokens_keep_their_persisted_values() {
        assert_eq!(BrowseView::DetailedList.token(), "list");
        assert_eq!(BrowseView::TextList.token(), "list-only");
    }

    #[test]
    fn only_grid_views_have_a_density() {
        assert_eq!(BrowseView::GridSmall.density(), Some(GridDensity::Small));
        assert_eq!(BrowseView::GridMedium.density(), Some(GridDensity::Medium));
        assert_eq!(BrowseView::GridLarge.density(), Some(GridDensity::Large));
        assert_eq!(BrowseView::DetailedList.density(), None);
        assert_eq!(BrowseView::TextList.density(), None);
        assert_eq!(BrowseView::DetailedList.grid_density(), GridDensity::Medium);
    }
}
