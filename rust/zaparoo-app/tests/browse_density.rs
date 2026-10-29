// Zaparoo Frontend
// Copyright (c) 2026 Wizzo Pty Ltd and the Zaparoo Project contributors.
// SPDX-License-Identifier: LicenseRef-PolyForm-Noncommercial-1.0.0

//! The browse view profiles (Grid - Small, Medium, Large and the lists) at
//! 240p, 480p, 540p and desktop resolutions, horizontal and rotated: the
//! shape each grid size resolves to, that the shape and the cover request
//! size stay in step, and that the lists and the Hub do not move.

use zaparoo_app::layouts::{self, Body, ThemeId, View};
use zaparoo_app::paged_grid::{self, Insets};
use zaparoo_app::sizing::{
    self, derive, games_grid_cover_box, games_grid_cover_source_size, games_grid_shape,
    snap_cover_tier, systems_grid_shape, GridDensity, GridKind, GridShape, Inputs, Tier,
};

const DENSITIES: [GridDensity; 3] = [GridDensity::Small, GridDensity::Medium, GridDensity::Large];

/// Landscape scenes: the CRT action-safe canvas, the three low framebuffer
/// sizes, two common desktop sizes with declared shapes, and three that
/// run the adaptive scorer.
const SCENES: &[(f64, f64, bool)] = &[
    (304.0, 228.0, true),
    (320.0, 240.0, false),
    (640.0, 480.0, false),
    (960.0, 540.0, false),
    (1280.0, 720.0, false),
    (1920.0, 1080.0, false),
    (1280.0, 800.0, false),
    (1440.0, 900.0, false),
    (2560.0, 1440.0, false),
];

fn inputs(width: f64, height: f64, crt: bool, rotated: bool, density: GridDensity) -> Inputs {
    // A rotated scene is laid out in the transposed logical dimensions.
    let (screen_width, screen_height) = if rotated {
        (height, width)
    } else {
        (width, height)
    };
    Inputs {
        screen_width,
        screen_height,
        crt_native_path: crt,
        bitmap_type: crt,
        swap_percentage_axes: rotated,
        systems_density: density,
        games_density: density,
        ..Inputs::default()
    }
}

fn each_scene(mut check: impl FnMut(&str, f64, f64, bool, bool)) {
    for &(width, height, crt) in SCENES {
        for rotated in [false, true] {
            let name = format!(
                "{width}x{height}{}{}",
                if crt { " crt" } else { "" },
                if rotated { " rotated" } else { "" }
            );
            check(&name, width, height, crt, rotated);
        }
    }
}

fn shape(kind: GridKind, inputs: &Inputs) -> GridShape {
    match kind {
        GridKind::Systems => systems_grid_shape(inputs, inputs.screen_width, inputs.screen_height),
        GridKind::Games => games_grid_shape(inputs, inputs.screen_width, inputs.screen_height),
    }
}

fn pages(shape: GridShape) -> i32 {
    shape.columns * shape.rows
}

#[test]
fn medium_is_the_established_grid_everywhere() {
    // The default inputs are Medium, which is what the sizing golden pins;
    // naming the density must change nothing.
    each_scene(|name, w, h, crt, rotated| {
        let named = inputs(w, h, crt, rotated, GridDensity::Medium);
        let default = Inputs {
            systems_density: GridDensity::default(),
            games_density: GridDensity::default(),
            ..named
        };
        assert_eq!(derive(&named), derive(&default), "{name}");
    });
    assert_eq!(GridDensity::default(), GridDensity::Medium);
}

#[test]
fn the_established_medium_pages_are_unchanged() {
    let at = |w: f64, h: f64, crt: bool, rotated: bool, kind: GridKind| {
        let i = inputs(w, h, crt, rotated, GridDensity::Medium);
        let s = shape(kind, &i);
        (s.columns, s.rows)
    };
    assert_eq!(at(320.0, 240.0, false, false, GridKind::Systems), (2, 2));
    assert_eq!(at(640.0, 480.0, false, false, GridKind::Systems), (3, 3));
    assert_eq!(at(960.0, 540.0, false, false, GridKind::Systems), (4, 3));
    assert_eq!(at(1920.0, 1080.0, false, false, GridKind::Systems), (4, 3));
    assert_eq!(at(1920.0, 1080.0, false, true, GridKind::Systems), (2, 3));
    assert_eq!(at(304.0, 228.0, true, false, GridKind::Systems), (3, 3));
    assert_eq!(at(320.0, 240.0, false, false, GridKind::Games), (3, 2));
    assert_eq!(at(640.0, 480.0, false, false, GridKind::Games), (4, 2));
    assert_eq!(at(960.0, 540.0, false, false, GridKind::Games), (5, 2));
    assert_eq!(at(1920.0, 1080.0, false, false, GridKind::Games), (5, 2));
    assert_eq!(at(1920.0, 1080.0, false, true, GridKind::Games), (2, 5));
    assert_eq!(at(304.0, 228.0, true, false, GridKind::Games), (3, 2));
}

#[test]
fn page_capacity_steps_from_small_to_large_at_every_scene() {
    for kind in [GridKind::Systems, GridKind::Games] {
        each_scene(|name, w, h, crt, rotated| {
            let [small, medium, large] =
                DENSITIES.map(|d| pages(shape(kind, &inputs(w, h, crt, rotated, d))));
            assert!(small > medium, "{kind:?} {name}: {small} vs {medium}");
            assert!(medium >= large, "{kind:?} {name}: {medium} vs {large}");
            // Every grid keeps at least a 2x2 page.
            assert!(large >= 4, "{kind:?} {name}: {large}");
        });
    }
}

#[test]
fn large_is_smaller_than_medium_wherever_medium_has_room() {
    for kind in [GridKind::Systems, GridKind::Games] {
        each_scene(|name, w, h, crt, rotated| {
            let medium = shape(kind, &inputs(w, h, crt, rotated, GridDensity::Medium));
            let large = shape(kind, &inputs(w, h, crt, rotated, GridDensity::Large));
            if pages(medium) > 4 {
                assert!(pages(large) < pages(medium), "{kind:?} {name}");
            }
        });
    }
}

#[test]
fn every_grid_size_keeps_readable_cells() {
    for kind in [GridKind::Systems, GridKind::Games] {
        each_scene(|name, w, h, crt, rotated| {
            for density in DENSITIES {
                let i = inputs(w, h, crt, rotated, density);
                let s = shape(kind, &i);
                let (cell_w, cell_h) = (
                    i.screen_width / f64::from(s.columns),
                    i.screen_height / f64::from(s.rows),
                );
                assert!(cell_w >= 56.0, "{kind:?} {density:?} {name}: {cell_w}");
                assert!(cell_h >= 48.0, "{kind:?} {density:?} {name}: {cell_h}");
            }
        });
    }
}

/// The grid band the way the Systems view measures it, fitted with the same
/// insets: every shape must land on whole pixels inside the band.
#[test]
fn every_grid_size_fits_the_band_in_whole_pixels() {
    each_scene(|name, w, h, crt, rotated| {
        for density in DENSITIES {
            let i = inputs(w, h, crt, rotated, density);
            let derived = derive(&i);
            let profile = layouts::profile(ThemeId::Default, View::GamesGrid, &i);
            let Body::Grid { grid, footer } = profile.body else {
                unreachable!("{name}: the games grid view resolves to a grid body");
            };
            let top =
                derived.header_bottom + profile.status.top_margin + profile.status.strip_height;
            let bottom = if derived.tier == Tier::T240 {
                derived.help_bar_height + footer.active_label_height
            } else {
                footer.grid_bottom_margin
            };
            let height = (i.screen_height as i32 - top - bottom).max(0);
            let insets = Insets {
                left: grid.left_inset,
                right: grid.right_inset,
                top: grid.top_inset,
                bottom: grid.bottom_inset,
                column_gap: grid.column_gap,
                row_gap: grid.row_gap,
            };
            for kind in [GridKind::Systems, GridKind::Games] {
                let s = shape(kind, &i);
                let fit = paged_grid::fit(
                    s.columns,
                    s.rows,
                    i.screen_width as i32,
                    height,
                    None,
                    false,
                    &insets,
                );
                assert!(
                    fit.cell_width > 0 && fit.cell_height > 0,
                    "{name} {density:?}"
                );
                assert!(
                    fit.content_width <= fit.available_width,
                    "{name} {density:?}"
                );
                assert!(
                    fit.content_height <= fit.available_height,
                    "{name} {density:?}"
                );
            }
        }
    });
}

/// The cover request size is the decode size of the shape on screen: both
/// come from the same rows, so a density change moves them together.
#[test]
fn cover_source_size_follows_the_grid_shape() {
    each_scene(|name, w, h, crt, rotated| {
        let mut previous = 0;
        for density in DENSITIES {
            let i = inputs(w, h, crt, rotated, density);
            let derived = derive(&i);
            let rows = games_grid_shape(&i, i.screen_width, i.screen_height).rows;
            assert_eq!(derived.games_grid_rows, rows, "{name} {density:?}");
            let edge = derived.press_edge_height;
            let tile_height = (i.screen_height / f64::from(rows)).ceil() as i32;
            let expected_box = tile_height - edge - i.pct_h(2.0) - (i.pct_h(5.5) + i.pct_h(0.4));
            let cover_box = games_grid_cover_box(&i, i.screen_width, i.screen_height);
            assert_eq!(cover_box, expected_box.max(1), "{name} {density:?}");
            let source = games_grid_cover_source_size(&i, i.screen_width, i.screen_height);
            assert_eq!(
                source,
                snap_cover_tier(f64::from(cover_box)),
                "{name} {density:?}"
            );
            // More tiles never ask for bigger covers.
            assert!(
                source >= previous,
                "{name} {density:?}: {source} < {previous}"
            );
            previous = source;
        }
    });
}

#[test]
fn a_smaller_grid_asks_for_smaller_covers_where_the_page_gains_rows() {
    let source = |density| {
        let i = inputs(640.0, 480.0, false, false, density);
        games_grid_cover_source_size(&i, i.screen_width, i.screen_height)
    };
    assert!(source(GridDensity::Small) < source(GridDensity::Medium));
}

#[test]
fn the_games_density_does_not_move_systems_and_back() {
    each_scene(|name, w, h, crt, rotated| {
        let base = inputs(w, h, crt, rotated, GridDensity::Medium);
        let games_small = Inputs {
            games_density: GridDensity::Small,
            ..base
        };
        assert_eq!(
            shape(GridKind::Systems, &games_small),
            shape(GridKind::Systems, &base),
            "{name}"
        );
        let systems_large = Inputs {
            systems_density: GridDensity::Large,
            ..base
        };
        assert_eq!(
            shape(GridKind::Games, &systems_large),
            shape(GridKind::Games, &base),
            "{name}"
        );
    });
}

#[test]
fn the_lists_and_the_hub_do_not_follow_the_density() {
    let lists = [
        View::SystemsList,
        View::SystemsListTate,
        View::GamesList,
        View::GamesListTate,
    ];
    each_scene(|name, w, h, crt, rotated| {
        let base = inputs(w, h, crt, rotated, GridDensity::Medium);
        let base_derived = derive(&base);
        for density in DENSITIES {
            let i = inputs(w, h, crt, rotated, density);
            let d = derive(&i);
            // Every Hub value, and the chrome the lists lay out in, match
            // Medium; only the four grid page counts differ.
            assert_eq!(d.hub_grid_columns, base_derived.hub_grid_columns, "{name}");
            assert_eq!(d.hub_grid_rows, base_derived.hub_grid_rows, "{name}");
            assert_eq!(d.hub_tile_width, base_derived.hub_tile_width, "{name}");
            assert_eq!(d.hub_tile_height, base_derived.hub_tile_height, "{name}");
            assert_eq!(
                d.hub_grid_height_fit, base_derived.hub_grid_height_fit,
                "{name}"
            );
            assert_eq!(d.header_bottom, base_derived.header_bottom, "{name}");
            assert_eq!(d.help_bar_height, base_derived.help_bar_height, "{name}");
            let masked = sizing::Derived {
                systems_grid_columns: base_derived.systems_grid_columns,
                systems_grid_rows: base_derived.systems_grid_rows,
                games_grid_columns: base_derived.games_grid_columns,
                games_grid_rows: base_derived.games_grid_rows,
                ..d.clone()
            };
            assert_eq!(masked, base_derived, "{name} {density:?}");
            for view in lists {
                assert_eq!(
                    layouts::profile(ThemeId::Default, view, &i),
                    layouts::profile(ThemeId::Default, view, &base),
                    "{name} {density:?} {view:?}"
                );
            }
            for view in [View::SystemsGrid, View::GamesGrid] {
                assert_eq!(
                    layouts::profile(ThemeId::Default, view, &i),
                    layouts::profile(ThemeId::Default, view, &base),
                    "{name} {density:?} {view:?}: the grid insets are not part of the density"
                );
            }
        }
    });
}
