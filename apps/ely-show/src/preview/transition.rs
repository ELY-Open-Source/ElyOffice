//! How two slides meet in each transition Ely draws.

/// Where a slide shows: x0, y0, x1, y1 as shares.
pub type Area = (f32, f32, f32, f32);

const WHOLE: Area = (0.0, 0.0, 1.0, 1.0);

/// One frame: offsets, shown areas and black over all.
#[derive(Clone, Debug, PartialEq)]
pub struct Frame {
    pub from_shift: (f32, f32),
    pub to_shift: (f32, f32),
    pub to_opacity: f32,
    /// Where the new slide shows, over the old.
    pub to_areas: Vec<Area>,
    pub black: f32,
    /// The old slide lies over the new one.
    pub old_on_top: bool,
}

/// Dissolve's squares a side.
const GRID: usize = 12;

/// The checkerboard's squares a side, as Impress has it.
const BOARD: usize = 10;

/// The new slide alone, in place.
pub fn done() -> Frame {
    Frame {
        from_shift: (0.0, 0.0),
        to_shift: (0.0, 0.0),
        to_opacity: 1.0,
        to_areas: vec![WHOLE],
        black: 0.0,
        old_on_top: false,
    }
}

/// The frame of `preset` at progress `p`, 0 to 1.
pub fn frame(preset: &str, p: f32) -> Frame {
    let p = p.clamp(0.0, 1.0);
    let base = done();
    match preset {
        // Down to black, then up from it.
        "fade-through-black" => Frame {
            to_opacity: if p < 0.5 { 0.0 } else { 1.0 },
            black: 1.0 - (2.0 * p - 1.0).abs(),
            ..base
        },
        "push-left" => Frame {
            from_shift: (-p, 0.0),
            to_shift: (1.0 - p, 0.0),
            ..base
        },
        "push-up" => Frame {
            from_shift: (0.0, -p),
            to_shift: (0.0, 1.0 - p),
            ..base
        },
        "cover-left" => Frame {
            to_shift: (1.0 - p, 0.0),
            ..base
        },
        // The old slide slides away; the new one waits beneath.
        "uncover-left" => Frame {
            from_shift: (-p, 0.0),
            old_on_top: true,
            ..base
        },
        "wipe-right" => Frame {
            to_areas: vec![(0.0, 0.0, p, 1.0)],
            ..base
        },
        "split-vertical-out" => Frame {
            to_areas: vec![(0.5 - p / 2.0, 0.0, 0.5 + p / 2.0, 1.0)],
            ..base
        },
        "dissolve" => Frame {
            to_areas: dissolved(p),
            ..base
        },
        "checkerboard-across" => Frame {
            to_areas: board(p),
            ..base
        },
        "checkerboard-down" => Frame {
            to_areas: (board(p).into_iter())
                // A quarter turn, as the kernel makes it.
                .map(|(x0, y0, x1, y1)| (1.0 - y1, x0, 1.0 - y0, x1))
                .collect(),
            ..base
        },
        "" => base,
        // Also for any Ely does not draw (#273).
        _ => Frame {
            to_opacity: p,
            ..base
        },
    }
}

/// Bars growing right, even rows a square behind.
fn board(p: f32) -> Vec<Area> {
    let side = 1.0 / BOARD as f32;
    (0..BOARD)
        .flat_map(|row| (0..=BOARD / 2).map(move |bar| (row, bar)))
        .filter_map(|(row, bar)| {
            let behind = 1 - row % 2;
            let from = (2 * bar) as f32 * side - behind as f32 * side;
            let (x0, x1) = (from.max(0.0), (from + 2.0 * side * p).min(1.0));
            let y = row as f32 * side;
            (x1 > x0).then_some((x0, y, x1, y + side))
        })
        .collect()
}

/// The new slide's squares shown at `p`, fixed scatter.
fn dissolved(p: f32) -> Vec<Area> {
    let count = GRID * GRID;
    let shown = (p * count as f32).round() as usize;
    let side = 1.0 / GRID as f32;
    // A stride coprime with the count visits every square once.
    (0..shown)
        .map(|n| (n * 89) % count)
        .map(|cell| {
            let (x, y) = ((cell % GRID) as f32 * side, (cell / GRID) as f32 * side);
            (x, y, x + side, y + side)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use ely_lok::show::TRANSITIONS;

    use super::*;

    const BOARDS: [&str; 2] = ["checkerboard-across", "checkerboard-down"];

    #[test]
    fn every_offered_transition_ends_on_the_new_slide_alone() {
        for preset in TRANSITIONS.into_iter().chain(BOARDS) {
            let end = frame(preset, 1.0);
            assert_eq!(
                (end.to_shift, end.to_opacity, end.black),
                ((0.0, 0.0), 1.0, 0.0),
                "{preset}"
            );
            let covered: f32 = end.to_areas.iter().map(|a| (a.2 - a.0) * (a.3 - a.1)).sum();
            assert!((covered - 1.0).abs() < 0.001, "{preset} covers {covered}");
        }
    }

    #[test]
    fn only_uncover_lays_the_old_slide_on_top() {
        for preset in TRANSITIONS.into_iter().chain(BOARDS) {
            assert_eq!(
                frame(preset, 0.5).old_on_top,
                preset == "uncover-left",
                "{preset}"
            );
        }
    }

    #[test]
    fn halfway_frames_mix_both_slides() {
        assert_eq!(frame("push-left", 0.5).from_shift, (-0.5, 0.0));
        assert_eq!(frame("wipe-right", 0.5).to_areas, [(0.0, 0.0, 0.5, 1.0)]);
        assert_eq!(frame("fade-through-black", 0.5).black, 1.0);
        let half = frame("dissolve", 0.5).to_areas;
        assert_eq!(half.len(), GRID * GRID / 2);
        let mut cells: Vec<_> = frame("dissolve", 1.0)
            .to_areas
            .iter()
            .map(|a| ((a.0 * 100.0) as i32, (a.1 * 100.0) as i32))
            .collect();
        cells.sort();
        cells.dedup();
        assert_eq!(cells.len(), GRID * GRID, "no square twice");
    }

    #[test]
    fn one_not_drawn_fades_and_none_stays_still() {
        for preset in ["fade-smoothly", "other", "venetian-blinds-vertical"] {
            assert_eq!(frame(preset, 0.4).to_opacity, 0.4, "{preset}");
        }
        assert_eq!(frame("", 0.4), done());
    }

    #[test]
    fn a_checkerboard_covers_its_share_without_overlap() {
        for (p, share) in [(0.0, 0.0), (0.25, 0.25), (0.5, 0.5), (1.0, 1.0)] {
            for preset in BOARDS {
                let areas = frame(preset, p).to_areas;
                let size = |a: &Area| (a.2 - a.0) * (a.3 - a.1);
                let covered: f32 = areas.iter().map(size).sum();
                assert!((covered - share).abs() < 0.03, "{preset} {p}: {covered}");
            }
        }
        // As in Impress, the first row lies behind.
        for (preset, first) in [("checkerboard-across", false), ("checkerboard-down", true)] {
            let half = frame(preset, 0.5).to_areas;
            let shown =
                |x: f32, y: f32| (half.iter()).any(|a| a.0 < x && x < a.2 && a.1 < y && y < a.3);
            assert_eq!(
                [shown(0.05, 0.05), shown(0.15, 0.15)],
                [first; 2],
                "{preset}"
            );
            assert_eq!(
                [shown(0.15, 0.05), shown(0.05, 0.15)],
                [!first; 2],
                "{preset}"
            );
        }
    }
}
