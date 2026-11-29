/*
 * C interface to the otserver Rust crates (crates/ffi).
 *
 * Link against libotserver_ffi.a. Only integers and byte buffers cross this
 * boundary, the caller owns every buffer, and nothing is kept after a call
 * returns. Keep this file in step with crates/ffi/src/lib.rs.
 */
#ifndef OTSERVER_H
#define OTSERVER_H

#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

/* Raised whenever a signature below changes. */
#define OTSERVER_ABI_VERSION 1

/* Negative return values. */
#define OTSERVER_ERR_INVALID_ARGUMENT (-1)
#define OTSERVER_ERR_BUFFER_TOO_SMALL (-2)
#define OTSERVER_ERR_INTERNAL (-3)

/* A cell that cannot be entered. Any other value is the extra cost of entering. */
#define OTSERVER_CELL_BLOCKED 255

/* The interface version the library was built with. Compare it with
 * OTSERVER_ABI_VERSION at startup and refuse to run on a mismatch. */
uint32_t otserver_abi_version(void);

/*
 * Finds a walking route on a grid of walk costs.
 *
 * cells:  width * height bytes, row by row.
 * out:    receives the steps as direction values: 0 north, 1 east, 2 south,
 *         3 west, 4 south-west, 5 south-east, 6 north-west, 7 north-east.
 * return: the number of steps written, 0 when there is no route or the walker
 *         is already there, or a negative OTSERVER_ERR_* value.
 */
int32_t otserver_find_path(const uint8_t* cells, uint32_t width, uint32_t height,
                           int32_t from_x, int32_t from_y, int32_t to_x, int32_t to_y,
                           uint8_t* out, uint32_t out_capacity);

/*
 * The same search with the limits of the Tibia 7.6 server, so it returns the
 * routes that server returns, including "no route" where it gives up early.
 * Call this from a 7.6 server that must not change behaviour; call
 * otserver_find_path everywhere else.
 */
int32_t otserver_find_path_7_6(const uint8_t* cells, uint32_t width, uint32_t height,
                               int32_t from_x, int32_t from_y, int32_t to_x, int32_t to_y,
                               uint8_t* out, uint32_t out_capacity);

#ifdef __cplusplus
}
#endif

#endif /* OTSERVER_H */
