//! Random inputs for property tests.
//!
//! A property test states something that must hold for every input and lets
//! `proptest` look for a counterexample. When it finds one it shrinks it to
//! the smallest failing case and saves it under `proptest-regressions/`, which
//! is committed so the case is replayed on every later run.

use otserver_pathfinding::{Cell, Point};
use proptest::prelude::*;

use crate::Map;

/// One cell: mostly free, a quarter blocked, some with an extra cost.
fn cell() -> impl Strategy<Value = u8> {
    prop_oneof![
        62 => Just(0_u8),
        25 => Just(Cell::BLOCKED_BYTE),
        10 => Just(30_u8),
        3 => Just(60_u8),
    ]
}

/// A random map up to `max_side` cells wide and tall, with the walker and the
/// destination anywhere on it.
///
/// The walker's own cell is always walkable, as a server reports it. The
/// destination may be blocked, and the two may be the same cell.
///
/// # Panics
/// When `max_side` is zero.
pub fn map(max_side: usize) -> impl Strategy<Value = Map> {
    assert!(max_side > 0, "a map needs at least one cell");
    (1..=max_side, 1..=max_side)
        .prop_flat_map(|(width, height)| {
            let size = width * height;
            (
                Just(width),
                Just(height),
                proptest::collection::vec(cell(), size),
                0..size,
                0..size,
                prop_oneof![Just(0_u8), Just(30_u8), Just(60_u8)],
            )
        })
        .prop_map(|(width, height, mut cells, from, to, own_cost)| {
            cells[from] = own_cost;
            let point = |index: usize| {
                Point::new(
                    i32::try_from(index % width).expect("test maps are small"),
                    i32::try_from(index / width).expect("test maps are small"),
                )
            };
            Map {
                cells,
                width,
                height,
                from: point(from),
                to: point(to),
            }
        })
}
