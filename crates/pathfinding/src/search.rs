//! A* over a [`CostGrid`].

use std::cmp::Reverse;
use std::collections::BinaryHeap;

use crate::{Cell, CostGrid, Direction, Point, SearchRules};

/// The eight neighbours of a position, in the order they are tried. The order
/// decides which of two equally cheap routes wins, so changing it changes the
/// routes walkers take.
const NEIGHBOURS: [(i32, i32); 8] = [
    (-1, 0),
    (0, 1),
    (1, 0),
    (0, -1),
    (-1, -1),
    (1, -1),
    (1, 1),
    (-1, 1),
];

struct Node {
    at: Point,
    /// Cost of the best known route from the destination to here.
    cost: u32,
    /// `cost` plus the estimate of what is left.
    score: u32,
    /// The next position towards the destination.
    towards_destination: Option<usize>,
    open: bool,
}

/// The cheapest possible cost between two points if nothing were in the way.
fn estimate(a: Point, b: Point, rules: &SearchRules) -> u32 {
    let dx = a.x.abs_diff(b.x);
    let dy = a.y.abs_diff(b.y);
    let diagonal = dx.min(dy);
    let straight = dx.max(dy) - diagonal;
    rules.diagonal_cost * diagonal + rules.straight_cost * straight
}

/// Finds the cheapest walking route from `from` to `to`.
///
/// Returns the steps to take in order, an empty list when `from` already is
/// `to`, and `None` when there is no route within `rules`.
///
/// The grid is the only source of truth about the map: a cell is entered if
/// and only if the grid says it is walkable. The caller therefore decides
/// whether the walker's own position counts as walkable and what it costs.
///
/// Two equally cheap routes are told apart the same way every time, so the
/// result is deterministic for a given grid.
#[must_use]
pub fn find_path(
    grid: &CostGrid<'_>,
    from: Point,
    to: Point,
    rules: &SearchRules,
) -> Option<Vec<Direction>> {
    grid.index(from)?;
    let destination = grid.index(to)?;
    if grid.cell(to) == Cell::Blocked {
        return None;
    }

    // Search from the destination back to the walker. The links then point
    // forwards along the route, so no reversal is needed at the end.
    let mut nodes: Vec<Node> = Vec::new();
    let mut node_at: Vec<Option<usize>> = vec![None; grid.width() * grid.height()];
    let mut open: BinaryHeap<Reverse<(u32, usize)>> = BinaryHeap::new();
    let mut expanded = 0_usize;

    let first_score = estimate(to, from, rules);
    nodes.push(Node {
        at: to,
        cost: 0,
        score: first_score,
        towards_destination: None,
        open: true,
    });
    node_at[destination] = Some(0);
    open.push(Reverse((first_score, 0)));

    let arrival = loop {
        if rules.max_expanded.is_some_and(|limit| expanded >= limit) {
            return None;
        }
        // Lowest score first; between equal scores, the position found first.
        let Reverse((score, current)) = open.pop()?;
        if !nodes[current].open || nodes[current].score != score {
            continue; // an outdated entry for a node that was updated or closed
        }
        let Node { at, cost, .. } = nodes[current];
        if at == from {
            break current;
        }

        for (dx, dy) in NEIGHBOURS {
            let next = Point::new(at.x + dx, at.y + dy);
            let Some(index) = grid.index(next) else {
                continue;
            };
            let Cell::Walkable { extra_cost } = grid.cell(next) else {
                continue;
            };
            let step = if dx != 0 && dy != 0 {
                rules.diagonal_cost
            } else {
                rules.straight_cost
            };
            let new_cost = cost + step + u32::from(extra_cost);

            let neighbour = if let Some(known) = node_at[index] {
                if nodes[known].cost <= new_cost {
                    continue;
                }
                if !nodes[known].open {
                    nodes[known].open = true;
                    expanded -= 1;
                }
                known
            } else {
                if rules
                    .max_discovered
                    .is_some_and(|limit| nodes.len() >= limit)
                {
                    return None;
                }
                nodes.push(Node {
                    at: next,
                    cost: 0,
                    score: 0,
                    towards_destination: None,
                    open: true,
                });
                node_at[index] = Some(nodes.len() - 1);
                nodes.len() - 1
            };

            let node = &mut nodes[neighbour];
            node.towards_destination = Some(current);
            node.cost = new_cost;
            node.score = new_cost + estimate(next, from, rules);
            open.push(Reverse((node.score, neighbour)));
        }

        nodes[current].open = false;
        expanded += 1;
    };

    let mut steps = Vec::new();
    let mut here = from;
    let mut link = nodes[arrival].towards_destination;
    while let Some(index) = link {
        let next = nodes[index].at;
        steps.extend(Direction::from_step(next.x - here.x, next.y - here.y));
        here = next;
        link = nodes[index].towards_destination;
    }
    Some(steps)
}

#[cfg(test)]
mod tests {
    use super::*;

    const X: u8 = Cell::BLOCKED_BYTE;

    fn walk(from: Point, steps: &[Direction]) -> Point {
        steps.iter().fold(from, |at, step| {
            let (dx, dy) = step.step();
            Point::new(at.x + dx, at.y + dy)
        })
    }

    #[test]
    fn goes_around_a_wall() {
        #[rustfmt::skip]
        let cells = [
            0, 0, X, 0, 0,
            0, 0, X, 0, 0,
            0, 0, 0, 0, 0,
        ];
        let grid = CostGrid::new(&cells, 5, 3).unwrap();
        let (from, to) = (Point::new(0, 0), Point::new(4, 0));
        let steps = find_path(&grid, from, to, &SearchRules::MODERN).unwrap();
        assert_eq!(walk(from, &steps), to);
        let mut at = from;
        for step in &steps {
            at = walk(at, &[*step]);
            assert_ne!(grid.cell(at), Cell::Blocked);
        }
    }

    #[test]
    fn prefers_a_longer_route_over_an_expensive_cell() {
        // Straight through the middle costs 10 + 60; around costs less.
        #[rustfmt::skip]
        let cells = [
            0, 0,  0,
            0, 60, 0,
            0, 0,  0,
        ];
        let grid = CostGrid::new(&cells, 3, 3).unwrap();
        let steps = find_path(
            &grid,
            Point::new(0, 1),
            Point::new(2, 1),
            &SearchRules::MODERN,
        )
        .unwrap();
        assert_ne!(steps, [Direction::East, Direction::East]);
    }

    #[test]
    fn no_route_to_a_blocked_or_walled_off_destination() {
        let grid = CostGrid::new(&[0, X], 2, 1).unwrap();
        assert_eq!(
            find_path(
                &grid,
                Point::new(0, 0),
                Point::new(1, 0),
                &SearchRules::MODERN
            ),
            None
        );

        let grid = CostGrid::new(&[0, X, 0], 3, 1).unwrap();
        assert_eq!(
            find_path(
                &grid,
                Point::new(0, 0),
                Point::new(2, 0),
                &SearchRules::MODERN
            ),
            None
        );
    }

    #[test]
    fn already_there_is_an_empty_route() {
        let grid = CostGrid::new(&[0], 1, 1).unwrap();
        let here = Point::new(0, 0);
        assert_eq!(
            find_path(&grid, here, here, &SearchRules::MODERN),
            Some(Vec::new())
        );
    }

    #[test]
    fn positions_outside_the_grid_have_no_route() {
        let grid = CostGrid::new(&[0, 0], 2, 1).unwrap();
        assert_eq!(
            find_path(
                &grid,
                Point::new(-1, 0),
                Point::new(1, 0),
                &SearchRules::MODERN
            ),
            None
        );
        assert_eq!(
            find_path(
                &grid,
                Point::new(0, 0),
                Point::new(2, 0),
                &SearchRules::MODERN
            ),
            None
        );
    }

    #[test]
    fn the_7_6_limits_give_up_where_modern_rules_keep_going() {
        // A wall across a 31 x 31 field with one gap at the bottom. Finding the
        // gap takes far more than 100 expansions.
        let mut cells = vec![0_u8; 31 * 31];
        for row in 0..30 {
            cells[row * 31 + 15] = X;
        }
        let grid = CostGrid::new(&cells, 31, 31).unwrap();
        let (from, to) = (Point::new(0, 0), Point::new(30, 0));
        let steps = find_path(&grid, from, to, &SearchRules::MODERN).unwrap();
        assert_eq!(walk(from, &steps), to);
        assert_eq!(find_path(&grid, from, to, &SearchRules::tibia_7_6()), None);
    }
}
