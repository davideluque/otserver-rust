//! The snapshot of the map a search runs on.

/// A position on a [`CostGrid`], counted from its top-left corner.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Point {
    /// Column, growing to the east.
    pub x: i32,
    /// Row, growing to the south.
    pub y: i32,
}

impl Point {
    /// A point at column `x`, row `y`.
    #[must_use]
    pub const fn new(x: i32, y: i32) -> Self {
        Self { x, y }
    }
}

/// What a walker finds in one grid position.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cell {
    /// Cannot be entered.
    Blocked,
    /// Can be entered, at this cost on top of the cost of the step itself.
    Walkable {
        /// For example a magic field the walker is not immune to.
        extra_cost: u8,
    },
}

impl Cell {
    /// The byte that marks a blocked cell in a [`CostGrid`].
    pub const BLOCKED_BYTE: u8 = u8::MAX;

    /// Reads a cell from its byte form: [`Cell::BLOCKED_BYTE`] is blocked and
    /// every other value is the extra cost of entering.
    #[must_use]
    pub const fn from_byte(byte: u8) -> Self {
        if byte == Self::BLOCKED_BYTE {
            Self::Blocked
        } else {
            Self::Walkable { extra_cost: byte }
        }
    }
}

/// Why a [`CostGrid`] could not be built.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GridError {
    /// Width or height is zero.
    Empty,
    /// The number of cells is not `width * height`.
    SizeMismatch {
        /// `width * height`.
        expected: usize,
        /// The length of the slice that was passed.
        actual: usize,
    },
}

impl std::fmt::Display for GridError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Empty => write!(f, "the grid has no cells"),
            Self::SizeMismatch { expected, actual } => {
                write!(f, "the grid needs {expected} cells but {actual} were given")
            }
        }
    }
}

impl std::error::Error for GridError {}

/// Walk costs for a rectangle of the map, row by row, borrowed from the caller.
#[derive(Clone, Copy, Debug)]
pub struct CostGrid<'a> {
    cells: &'a [u8],
    width: usize,
    height: usize,
}

impl<'a> CostGrid<'a> {
    /// Wraps `cells`, which holds `width * height` bytes in the form
    /// [`Cell::from_byte`] reads.
    ///
    /// # Errors
    /// When the grid is empty or `cells` has the wrong length.
    pub const fn new(cells: &'a [u8], width: usize, height: usize) -> Result<Self, GridError> {
        if width == 0 || height == 0 {
            return Err(GridError::Empty);
        }
        let Some(expected) = width.checked_mul(height) else {
            return Err(GridError::SizeMismatch {
                expected: usize::MAX,
                actual: cells.len(),
            });
        };
        if cells.len() != expected {
            return Err(GridError::SizeMismatch {
                expected,
                actual: cells.len(),
            });
        }
        Ok(Self {
            cells,
            width,
            height,
        })
    }

    /// Number of columns.
    #[must_use]
    pub const fn width(&self) -> usize {
        self.width
    }

    /// Number of rows.
    #[must_use]
    pub const fn height(&self) -> usize {
        self.height
    }

    /// The position of `point` in the cell slice, when it is on the grid.
    pub(crate) fn index(&self, point: Point) -> Option<usize> {
        let x = usize::try_from(point.x).ok().filter(|&x| x < self.width)?;
        let y = usize::try_from(point.y).ok().filter(|&y| y < self.height)?;
        Some(y * self.width + x)
    }

    /// The cell at `point`. Everything outside the grid is blocked.
    #[must_use]
    pub fn cell(&self, point: Point) -> Cell {
        self.index(point)
            .map_or(Cell::Blocked, |i| Cell::from_byte(self.cells[i]))
    }
}
