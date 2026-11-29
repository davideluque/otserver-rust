//! Checking a route against a map.

use otserver_pathfinding::{Cell, CostGrid, Direction, Point, SearchRules};

use crate::Map;

/// Where a walker ends up after taking `steps` from `from`.
#[must_use]
pub fn walk(from: Point, steps: &[Direction]) -> Point {
    steps.iter().fold(from, |at, step| {
        let (dx, dy) = step.step();
        Point::new(at.x + dx, at.y + dy)
    })
}

/// What it costs to walk `steps` from `from`, or `None` when a step leaves the
/// grid or enters a blocked cell.
#[must_use]
pub fn cost(
    grid: &CostGrid<'_>,
    from: Point,
    steps: &[Direction],
    rules: &SearchRules,
) -> Option<u32> {
    let mut at = from;
    let mut total = 0;
    for step in steps {
        let (dx, dy) = step.step();
        at = Point::new(at.x + dx, at.y + dy);
        let Cell::Walkable { extra_cost } = grid.cell(at) else {
            return None;
        };
        let move_cost = if dx != 0 && dy != 0 {
            rules.diagonal_cost
        } else {
            rules.straight_cost
        };
        total += move_cost + u32::from(extra_cost);
    }
    Some(total)
}

/// The map with the route drawn on it as `*`, for failure messages.
#[must_use]
pub fn render(map: &Map, steps: &[Direction]) -> String {
    let mut picture: Vec<Vec<char>> = (0..map.height)
        .map(|y| {
            (0..map.width)
                .map(|x| match map.cells[y * map.width + x] {
                    Cell::BLOCKED_BYTE => '#',
                    0 => '.',
                    extra => char::from_digit(u32::from(extra / 10).min(9), 10).unwrap_or('?'),
                })
                .collect()
        })
        .collect();
    let mut mark = |point: Point, character: char| {
        if let (Ok(x), Ok(y)) = (usize::try_from(point.x), usize::try_from(point.y))
            && y < map.height
            && x < map.width
        {
            picture[y][x] = character;
        }
    };
    let mut at = map.from;
    for step in steps {
        let (dx, dy) = step.step();
        at = Point::new(at.x + dx, at.y + dy);
        mark(at, '*');
    }
    mark(map.from, 'S');
    mark(map.to, 'D');
    picture
        .into_iter()
        .map(|row| row.into_iter().collect::<String>())
        .collect::<Vec<_>>()
        .join("\n")
}

/// Asserts that `steps` is a route a walker could really take on `map`: every
/// step lands on a walkable cell and the last one lands on the destination.
///
/// # Panics
/// When the route is not valid, with the map and the route drawn.
pub fn assert_valid(map: &Map, steps: &[Direction]) {
    let grid = map.grid();
    let mut at = map.from;
    for (number, step) in steps.iter().enumerate() {
        let (dx, dy) = step.step();
        at = Point::new(at.x + dx, at.y + dy);
        assert!(
            matches!(grid.cell(at), Cell::Walkable { .. }),
            "step {number} ({step:?}) enters a cell that cannot be walked on:\n{}",
            render(map, steps)
        );
    }
    assert_eq!(
        at,
        map.to,
        "the route does not end at the destination:\n{}",
        render(map, steps)
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn draws_the_route_on_the_map() {
        let map = Map::parse("S.D");
        assert_eq!(render(&map, &[Direction::East, Direction::East]), "S*D");
    }

    #[test]
    fn costs_a_route_and_rejects_one_through_a_wall() {
        let map = Map::parse("S2D");
        let rules = SearchRules::new();
        assert_eq!(
            cost(
                &map.grid(),
                map.from,
                &[Direction::East, Direction::East],
                &rules
            ),
            Some(40)
        );

        let walled = Map::parse("S#D");
        assert_eq!(
            cost(
                &walled.grid(),
                walled.from,
                &[Direction::East, Direction::East],
                &rules
            ),
            None
        );
    }

    #[test]
    #[should_panic(expected = "does not end at the destination")]
    fn a_route_that_stops_short_fails() {
        let map = Map::parse("S.D");
        assert_valid(&map, &[Direction::East]);
    }
}
