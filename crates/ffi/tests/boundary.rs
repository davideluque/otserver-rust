//! The C entry points must give the same answers as the Rust functions they
//! wrap, and must never write outside the buffer they are given.

// Calling the C entry points is the point of this file.
#![allow(unsafe_code)]

use otserver_ffi::{OTSERVER_ERR_BUFFER_TOO_SMALL, otserver_find_path, otserver_find_path_7_6};
use otserver_pathfinding::{SearchRules, find_path};
use otserver_testkit::{Map, strategies};
use proptest::prelude::*;

type EntryPoint =
    unsafe extern "C" fn(*const u8, u32, u32, i32, i32, i32, i32, *mut u8, u32) -> i32;

/// Calls an entry point with `capacity` bytes of output, surrounded by guard
/// bytes. Returns the status and the bytes written, and fails if a guard byte
/// was touched.
fn call(entry: EntryPoint, map: &Map, capacity: usize) -> (i32, Vec<u8>) {
    const GUARD: u8 = 0xA5;
    let mut buffer = vec![GUARD; capacity + 16];
    let width = u32::try_from(map.width).unwrap();
    let height = u32::try_from(map.height).unwrap();
    // SAFETY: `cells` is `width * height` bytes and the output pointer is
    // valid for `capacity` bytes, with eight guard bytes on each side.
    let status = unsafe {
        entry(
            map.cells.as_ptr(),
            width,
            height,
            map.from.x,
            map.from.y,
            map.to.x,
            map.to.y,
            buffer.as_mut_ptr().add(8),
            u32::try_from(capacity).unwrap(),
        )
    };
    assert!(
        buffer[..8].iter().all(|&byte| byte == GUARD),
        "wrote before the buffer"
    );
    assert!(
        buffer[8 + capacity..].iter().all(|&byte| byte == GUARD),
        "wrote past the buffer"
    );
    let written = usize::try_from(status).unwrap_or(0);
    (status, buffer[8..8 + written].to_vec())
}

fn expected(map: &Map, rules: &SearchRules) -> Vec<u8> {
    find_path(&map.grid(), map.from, map.to, rules)
        .unwrap_or_default()
        .into_iter()
        .map(|step| step as u8)
        .collect()
}

proptest! {
    #[test]
    fn find_path_matches_the_library(map in strategies::map(24)) {
        let want = expected(&map, &SearchRules::new());
        let (status, steps) = call(otserver_find_path, &map, 1024);
        prop_assert_eq!(usize::try_from(status), Ok(want.len()));
        prop_assert_eq!(steps, want);
    }

    #[test]
    fn find_path_7_6_matches_the_library(map in strategies::map(24)) {
        let want = expected(&map, &SearchRules::tibia_7_6());
        let (status, steps) = call(otserver_find_path_7_6, &map, 1024);
        prop_assert_eq!(usize::try_from(status), Ok(want.len()));
        prop_assert_eq!(steps, want);
    }

    #[test]
    fn a_buffer_of_exactly_the_right_size_is_enough(map in strategies::map(24)) {
        let want = expected(&map, &SearchRules::new());
        // `call` fails if anything is written past these `want.len()` bytes.
        let (status, steps) = call(otserver_find_path, &map, want.len());
        prop_assert_eq!(usize::try_from(status), Ok(want.len()));
        prop_assert_eq!(steps, want);
    }

    #[test]
    fn a_buffer_one_byte_short_is_refused_and_left_alone(map in strategies::map(24)) {
        let want = expected(&map, &SearchRules::new());
        prop_assume!(!want.is_empty());
        let (status, _) = call(otserver_find_path, &map, want.len() - 1);
        prop_assert_eq!(status, OTSERVER_ERR_BUFFER_TOO_SMALL);
    }
}
