//! Slow, obviously correct answers to compare fast code with.

use otserver_pathfinding::{Cell, CostGrid, Point, SearchRules};

/// The cost of the cheapest route from `from` to `to`, or `None` when there is
/// none. This is plain Dijkstra with no estimate and no limits: too slow for a
/// server, simple enough to trust.
///
/// Like the real search, it does not charge for the cell the walker starts on
/// and does not care whether that cell is walkable.
#[must_use]
pub fn cheapest_cost(
    grid: &CostGrid<'_>,
    from: Point,
    to: Point,
    rules: &SearchRules,
) -> Option<u32> {
    let size = grid.width() * grid.height();
    let index = |point: Point| -> Option<usize> {
        let x = usize::try_from(point.x)
            .ok()
            .filter(|&x| x < grid.width())?;
        let y = usize::try_from(point.y)
            .ok()
            .filter(|&y| y < grid.height())?;
        Some(y * grid.width() + x)
    };
    let start = index(from)?;
    let goal = index(to)?;
    if grid.cell(to) == Cell::Blocked {
        return None;
    }

    let mut best: Vec<Option<u32>> = vec![None; size];
    let mut done = vec![false; size];
    let mut points = vec![from; size];
    best[start] = Some(0);

    loop {
        // The unfinished position with the lowest cost so far.
        let current = (0..size)
            .filter(|&i| !done[i])
            .filter_map(|i| best[i].map(|cost| (cost, i)))
            .min()?;
        let (cost, here) = current;
        if here == goal {
            return Some(cost);
        }
        done[here] = true;
        let at = points[here];
        for dx in -1..=1 {
            for dy in -1..=1 {
                if dx == 0 && dy == 0 {
                    continue;
                }
                let next = Point::new(at.x + dx, at.y + dy);
                let Some(next_index) = index(next) else {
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
                let candidate = cost + step + u32::from(extra_cost);
                if best[next_index].is_none_or(|known| candidate < known) {
                    best[next_index] = Some(candidate);
                    points[next_index] = next;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Map;

    #[test]
    fn two_straight_steps_beat_one_diagonal() {
        let map = Map::parse(
            "
            S.
            .D
            ",
        );
        assert_eq!(
            cheapest_cost(&map.grid(), map.from, map.to, &SearchRules::new()),
            Some(20)
        );
    }

    #[test]
    fn a_walled_off_destination_has_no_cost() {
        let map = Map::parse("S#D");
        assert_eq!(
            cheapest_cost(&map.grid(), map.from, map.to, &SearchRules::new()),
            None
        );
    }
}
