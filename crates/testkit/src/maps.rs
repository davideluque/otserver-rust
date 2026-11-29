//! Maps drawn as text.

use otserver_pathfinding::{Cell, CostGrid, Point};

/// A small map for a test, with a walker and a destination on it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Map {
    /// Walk costs, row by row, in the byte form a [`CostGrid`] reads.
    pub cells: Vec<u8>,
    /// Number of columns.
    pub width: usize,
    /// Number of rows.
    pub height: usize,
    /// Where the walker stands.
    pub from: Point,
    /// Where the walker wants to go.
    pub to: Point,
}

impl Map {
    /// Reads a map from a picture, one line per row:
    ///
    /// | Character | Meaning |
    /// | --- | --- |
    /// | `.` | free |
    /// | `#` | blocked |
    /// | `S` | the walker, on a free cell |
    /// | `D` | the destination, on a free cell |
    /// | `1` to `9` | free, with an extra cost of ten times the digit |
    ///
    /// Leading and trailing blank lines and the indentation of each line are
    /// ignored, so the picture can be indented with the test around it.
    ///
    /// # Panics
    /// When the picture is not a rectangle, has an unknown character, or does
    /// not have exactly one `S` and one `D`. A test with a malformed map
    /// should fail loudly, not test something else.
    #[must_use]
    pub fn parse(picture: &str) -> Self {
        let rows: Vec<&str> = picture
            .lines()
            .map(str::trim)
            .filter(|row| !row.is_empty())
            .collect();
        assert!(!rows.is_empty(), "the map picture is empty");
        let width = rows[0].chars().count();
        let height = rows.len();

        let mut cells = Vec::with_capacity(width * height);
        let (mut from, mut to) = (None, None);
        for (y, row) in rows.iter().enumerate() {
            assert_eq!(
                row.chars().count(),
                width,
                "row {y} of the map picture has a different length"
            );
            for (x, character) in row.chars().enumerate() {
                let here = Point::new(coordinate(x), coordinate(y));
                cells.push(match character {
                    '.' => 0,
                    '#' => Cell::BLOCKED_BYTE,
                    'S' => {
                        assert!(
                            from.replace(here).is_none(),
                            "the map picture has more than one S"
                        );
                        0
                    }
                    'D' => {
                        assert!(
                            to.replace(here).is_none(),
                            "the map picture has more than one D"
                        );
                        0
                    }
                    '1'..='9' => (character as u8 - b'0') * 10,
                    other => panic!("unknown character {other:?} in the map picture"),
                });
            }
        }
        Self {
            cells,
            width,
            height,
            from: from.expect("the map picture has no S"),
            to: to.expect("the map picture has no D"),
        }
    }

    /// The map as the grid a search runs on.
    ///
    /// # Panics
    /// Never for a map built by [`Map::parse`]; a hand-built `Map` whose
    /// `cells` do not match its size panics.
    #[must_use]
    pub fn grid(&self) -> CostGrid<'_> {
        CostGrid::new(&self.cells, self.width, self.height).expect("the map is a full rectangle")
    }
}

fn coordinate(value: usize) -> i32 {
    i32::try_from(value).expect("test maps are small")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_a_picture() {
        let map = Map::parse(
            "
            S.#
            .3D
            ",
        );
        assert_eq!((map.width, map.height), (3, 2));
        assert_eq!(map.cells, [0, 0, 255, 0, 30, 0]);
        assert_eq!((map.from, map.to), (Point::new(0, 0), Point::new(2, 1)));
    }

    #[test]
    #[should_panic(expected = "has no D")]
    fn a_picture_without_a_destination_is_rejected() {
        let _ = Map::parse("S..");
    }

    #[test]
    #[should_panic(expected = "different length")]
    fn a_ragged_picture_is_rejected() {
        let _ = Map::parse("S..\n.D");
    }
}
