//! C interface to the otserver crates.
//!
//! This is the only crate in the workspace that uses `unsafe`. Each function
//! here checks its arguments, turns raw pointers into slices, and hands over
//! to safe code in another crate. `include/otserver.h` declares the same
//! functions for C and C++; keep the two in step and raise
//! [`OTSERVER_ABI_VERSION`] when a signature changes.
//!
//! Rules for everything exported from here:
//!
//! - only integers and pointers to bytes cross the boundary,
//! - the caller allocates and frees every buffer,
//! - nothing is kept after a call returns,
//! - a panic never crosses into the caller: it becomes [`OTSERVER_ERR_INTERNAL`].

#![allow(unsafe_code)]

use std::panic::{AssertUnwindSafe, catch_unwind};

use otserver_pathfinding::{CostGrid, Point, SearchRules, find_path};

/// Raised whenever a signature in this file changes.
pub const OTSERVER_ABI_VERSION: u32 = 1;

/// An argument was null, zero-sized or did not fit.
pub const OTSERVER_ERR_INVALID_ARGUMENT: i32 = -1;
/// The output buffer is too small for the result.
pub const OTSERVER_ERR_BUFFER_TOO_SMALL: i32 = -2;
/// A bug in this library. The caller should fall back and report it.
pub const OTSERVER_ERR_INTERNAL: i32 = -3;

/// The interface version this library was built with, to compare with the
/// `OTSERVER_ABI_VERSION` in the header the caller was compiled against.
#[unsafe(no_mangle)]
pub extern "C" fn otserver_abi_version() -> u32 {
    OTSERVER_ABI_VERSION
}

/// Finds a walking route on a grid of walk costs.
///
/// `cells` holds `width * height` bytes, row by row: 255 is blocked, any other
/// value is the extra cost of entering that cell. The steps are written to
/// `out` as direction values (0 north, 1 east, 2 south, 3 west, 4 south-west,
/// 5 south-east, 6 north-west, 7 north-east).
///
/// Returns the number of steps written, 0 when there is no route or the walker
/// is already there, or a negative `OTSERVER_ERR_*` value.
///
/// # Safety
/// `cells` must be valid for reading `width * height` bytes and `out` for
/// writing `out_capacity` bytes, for the whole call, and they must not overlap.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn otserver_find_path(
    cells: *const u8,
    width: u32,
    height: u32,
    from_x: i32,
    from_y: i32,
    to_x: i32,
    to_y: i32,
    out: *mut u8,
    out_capacity: u32,
) -> i32 {
    // SAFETY: the caller upholds this function's contract, which is the same.
    unsafe {
        find_path_with(
            &SearchRules::MODERN,
            cells,
            (width, height),
            Point::new(from_x, from_y),
            Point::new(to_x, to_y),
            out,
            out_capacity,
        )
    }
}

/// [`otserver_find_path`] with the search limits of the Tibia 7.6 server, so
/// it returns the routes that server returns, including "no route" where it
/// gives up early. Call this one from a 7.6 server that must not change its
/// behaviour; call [`otserver_find_path`] everywhere else.
///
/// # Safety
/// The same as [`otserver_find_path`].
#[unsafe(no_mangle)]
pub unsafe extern "C" fn otserver_find_path_7_6(
    cells: *const u8,
    width: u32,
    height: u32,
    from_x: i32,
    from_y: i32,
    to_x: i32,
    to_y: i32,
    out: *mut u8,
    out_capacity: u32,
) -> i32 {
    // SAFETY: the caller upholds this function's contract, which is the same.
    unsafe {
        find_path_with(
            &SearchRules::tibia_7_6(),
            cells,
            (width, height),
            Point::new(from_x, from_y),
            Point::new(to_x, to_y),
            out,
            out_capacity,
        )
    }
}

/// # Safety
/// `cells` must be valid for reading `size.0 * size.1` bytes and `out` for
/// writing `out_capacity` bytes, and they must not overlap.
unsafe fn find_path_with(
    rules: &SearchRules,
    cells: *const u8,
    size: (u32, u32),
    from: Point,
    to: Point,
    out: *mut u8,
    out_capacity: u32,
) -> i32 {
    if cells.is_null() || out.is_null() {
        return OTSERVER_ERR_INVALID_ARGUMENT;
    }
    let (Ok(width), Ok(height), Ok(out_capacity)) = (
        usize::try_from(size.0),
        usize::try_from(size.1),
        usize::try_from(out_capacity),
    ) else {
        return OTSERVER_ERR_INVALID_ARGUMENT;
    };
    let Some(cell_count) = width.checked_mul(height).filter(|&count| count > 0) else {
        return OTSERVER_ERR_INVALID_ARGUMENT;
    };

    // SAFETY: `cells` is non-null and the caller guarantees it is readable for
    // `width * height` bytes for the duration of the call.
    let cells = unsafe { std::slice::from_raw_parts(cells, cell_count) };

    let result = catch_unwind(AssertUnwindSafe(|| {
        let grid = CostGrid::new(cells, width, height).ok()?;
        find_path(&grid, from, to, rules)
    }));
    let steps = match result {
        Ok(Some(steps)) => steps,
        Ok(None) => return 0,
        Err(_) => return OTSERVER_ERR_INTERNAL,
    };
    let Ok(count) = i32::try_from(steps.len()) else {
        return OTSERVER_ERR_BUFFER_TOO_SMALL;
    };
    if steps.len() > out_capacity {
        return OTSERVER_ERR_BUFFER_TOO_SMALL;
    }

    // SAFETY: `out` is non-null, the caller guarantees it is writable for
    // `out_capacity` bytes, and `steps.len()` is no larger than that.
    let out = unsafe { std::slice::from_raw_parts_mut(out, steps.len()) };
    for (slot, step) in out.iter_mut().zip(&steps) {
        *slot = *step as u8;
    }
    count
}

#[cfg(test)]
mod tests {
    use super::*;

    fn call(cells: &[u8], width: u32, height: u32, out: &mut [u8]) -> i32 {
        let capacity = u32::try_from(out.len()).unwrap();
        // SAFETY: both buffers are live slices of the stated sizes.
        unsafe {
            otserver_find_path(
                cells.as_ptr(),
                width,
                height,
                0,
                0,
                2,
                0,
                out.as_mut_ptr(),
                capacity,
            )
        }
    }

    #[test]
    fn writes_the_steps_and_returns_their_count() {
        let mut out = [9_u8; 8];
        assert_eq!(call(&[0, 0, 0], 3, 1, &mut out), 2);
        assert_eq!(out[..2], [1, 1]); // east, east
    }

    #[test]
    fn reports_bad_arguments_and_small_buffers() {
        let mut out = [0_u8; 8];
        assert_eq!(
            call(&[0, 0, 0], 0, 1, &mut out),
            OTSERVER_ERR_INVALID_ARGUMENT
        );
        assert_eq!(
            call(&[0, 0, 0], 3, 1, &mut out[..1]),
            OTSERVER_ERR_BUFFER_TOO_SMALL
        );
        // SAFETY: the null pointer is rejected before it is used.
        let null =
            unsafe { otserver_find_path(std::ptr::null(), 3, 1, 0, 0, 2, 0, out.as_mut_ptr(), 8) };
        assert_eq!(null, OTSERVER_ERR_INVALID_ARGUMENT);
    }

    #[test]
    fn no_route_is_zero() {
        let mut out = [0_u8; 8];
        assert_eq!(call(&[0, 255, 0], 3, 1, &mut out), 0);
    }
}
