//! Route search on maps drawn as text.
//!
//! Each test is one situation a player could see. Add a picture here when a
//! bug report describes a place where a walker took the wrong route.

use otserver_pathfinding::{Direction, SearchRules, find_path};
use otserver_testkit::{Map, routes};

fn route(map: &Map) -> Option<Vec<Direction>> {
    find_path(&map.grid(), map.from, map.to, &SearchRules::new())
}

#[test]
fn walks_straight_across_open_ground() {
    let map = Map::parse("S...D");
    assert_eq!(route(&map), Some(vec![Direction::East; 4]));
}

#[test]
fn goes_around_a_wall_through_the_only_gap() {
    let map = Map::parse(
        "
        S.#.D
        ..#..
        ..#..
        .....
        ",
    );
    let steps = route(&map).expect("there is a way around");
    routes::assert_valid(&map, &steps);
}

#[test]
fn avoids_a_costly_cell_when_the_way_around_is_cheaper() {
    let map = Map::parse(
        "
        ...
        S6D
        ...
        ",
    );
    let steps = route(&map).expect("the destination is reachable");
    routes::assert_valid(&map, &steps);
    assert_ne!(
        steps,
        [Direction::East, Direction::East],
        "walked through the costly cell"
    );
}

#[test]
fn walks_through_a_costly_cell_when_there_is_no_other_way() {
    let map = Map::parse("S6D");
    assert_eq!(route(&map), Some(vec![Direction::East, Direction::East]));
}

#[test]
fn steps_diagonally_between_two_walls() {
    // Tibia lets a walker pass diagonally between two blocked cells.
    let map = Map::parse(
        "
        S#
        #D
        ",
    );
    assert_eq!(route(&map), Some(vec![Direction::SouthEast]));
}

#[test]
fn finds_no_route_into_a_sealed_room() {
    let map = Map::parse(
        "
        S.###
        ..#D#
        ..###
        ",
    );
    assert_eq!(route(&map), None);
}

#[test]
fn standing_on_the_destination_is_an_empty_route() {
    let mut map = Map::parse("SD");
    map.to = map.from;
    assert_eq!(route(&map), Some(Vec::new()));
}

#[test]
fn the_7_6_rules_give_up_on_a_route_that_needs_a_long_search() {
    let wall = format!("{}#{}\n", ".".repeat(15), ".".repeat(15));
    let top = format!("S{}#{}D\n", ".".repeat(14), ".".repeat(14));
    let gap = format!("{}\n", ".".repeat(31));
    let map = Map::parse(&format!("{top}{}{gap}", wall.repeat(29)));

    let steps = route(&map).expect("the default rules search until they find the gap");
    routes::assert_valid(&map, &steps);
    assert_eq!(
        find_path(&map.grid(), map.from, map.to, &SearchRules::tibia_7_6()),
        None
    );
}
