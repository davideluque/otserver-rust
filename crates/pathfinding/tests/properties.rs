//! Things that must hold for every map, checked on random ones.

use otserver_pathfinding::{SearchRules, find_path};
use otserver_testkit::{oracle, routes, strategies};
use proptest::prelude::*;

proptest! {
    /// A route is returned exactly when one exists, and it can be walked.
    #[test]
    fn finds_a_walkable_route_whenever_one_exists(map in strategies::map(24)) {
        let rules = SearchRules::new();
        let grid = map.grid();
        let found = find_path(&grid, map.from, map.to, &rules);
        let cheapest = oracle::cheapest_cost(&grid, map.from, map.to, &rules);

        prop_assert_eq!(found.is_some(), cheapest.is_some(), "\n{}", routes::render(&map, &[]));
        if let (Some(steps), Some(cheapest)) = (found, cheapest) {
            routes::assert_valid(&map, &steps);
            let cost = routes::cost(&grid, map.from, &steps, &rules);
            prop_assert!(cost >= Some(cheapest), "cheaper than the cheapest route: {cost:?} < {cheapest}");
        }
    }

    /// The route found is as cheap as any route can be.
    #[test]
    #[ignore = "known gap: the estimate inherited from 7.6 overestimates diagonals, see issue #2"]
    fn returns_the_cheapest_route(map in strategies::map(24)) {
        let rules = SearchRules::new();
        let grid = map.grid();
        if let Some(steps) = find_path(&grid, map.from, map.to, &rules) {
            let cost = routes::cost(&grid, map.from, &steps, &rules);
            let cheapest = oracle::cheapest_cost(&grid, map.from, map.to, &rules);
            prop_assert_eq!(cost, cheapest, "\n{}", routes::render(&map, &steps));
        }
    }

    /// The same question always gets the same answer.
    #[test]
    fn is_deterministic(map in strategies::map(24)) {
        let rules = SearchRules::new();
        let grid = map.grid();
        prop_assert_eq!(
            find_path(&grid, map.from, map.to, &rules),
            find_path(&grid, map.from, map.to, &rules)
        );
    }

    /// The 7.6 limits only make the search give up earlier. When it does find
    /// a route, it is the route the default rules find.
    #[test]
    fn the_7_6_rules_only_give_up_earlier(map in strategies::map(40)) {
        let grid = map.grid();
        let limited = find_path(&grid, map.from, map.to, &SearchRules::tibia_7_6());
        if limited.is_some() {
            prop_assert_eq!(limited, find_path(&grid, map.from, map.to, &SearchRules::new()));
        }
    }
}
