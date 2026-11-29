//! Walking route search on a grid of walk costs.
//!
//! This crate knows nothing about tiles, creatures or network protocols. The
//! caller describes the surroundings as a [`CostGrid`] and gets back the
//! [`Direction`]s to walk. That keeps it usable from a server written in any
//! language, and from any protocol version.
//!
//! Anything that exists only to match one protocol version is named for that
//! version. Here that is [`SearchRules::tibia_7_6`].

mod grid;
mod rules;
mod search;

pub use grid::{Cell, CostGrid, GridError, Point};
pub use rules::SearchRules;
pub use search::find_path;

/// One step on the map.
///
/// The numeric values are part of the C interface and match the direction
/// numbering Open Tibia servers use internally.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum Direction {
    /// Up the screen: `y - 1`.
    North = 0,
    /// `x + 1`.
    East = 1,
    /// Down the screen: `y + 1`.
    South = 2,
    /// `x - 1`.
    West = 3,
    /// `x - 1`, `y + 1`.
    SouthWest = 4,
    /// `x + 1`, `y + 1`.
    SouthEast = 5,
    /// `x - 1`, `y - 1`.
    NorthWest = 6,
    /// `x + 1`, `y - 1`.
    NorthEast = 7,
}

impl Direction {
    /// The direction of a single step of `(dx, dy)`, if it is one.
    #[must_use]
    pub const fn from_step(dx: i32, dy: i32) -> Option<Self> {
        match (dx, dy) {
            (0, -1) => Some(Self::North),
            (1, 0) => Some(Self::East),
            (0, 1) => Some(Self::South),
            (-1, 0) => Some(Self::West),
            (-1, 1) => Some(Self::SouthWest),
            (1, 1) => Some(Self::SouthEast),
            (-1, -1) => Some(Self::NorthWest),
            (1, -1) => Some(Self::NorthEast),
            _ => None,
        }
    }

    /// The change in `(x, y)` this step makes.
    #[must_use]
    pub const fn step(self) -> (i32, i32) {
        match self {
            Self::North => (0, -1),
            Self::East => (1, 0),
            Self::South => (0, 1),
            Self::West => (-1, 0),
            Self::SouthWest => (-1, 1),
            Self::SouthEast => (1, 1),
            Self::NorthWest => (-1, -1),
            Self::NorthEast => (1, -1),
        }
    }
}
