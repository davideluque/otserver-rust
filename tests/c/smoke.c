/*
 * Compiled as strict C11, so it fails if include/otserver.h stops being valid
 * C, and linked against the library, so it fails if a declared function is
 * missing. Run with scripts/c-smoke.sh.
 */
#include "otserver.h"

#include <stddef.h>
#include <stdio.h>

static int failures = 0;

static void check(int condition, const char* what)
{
	if(!condition){
		printf("FAILED: %s\n", what);
		++failures;
	}
}

int main(void)
{
	/* Three free cells in a row; walk from the first to the last. */
	const uint8_t cells[3] = {0, 0, 0};
	uint8_t steps[8] = {0};
	int32_t count;

	check(otserver_abi_version() == OTSERVER_ABI_VERSION, "header and library agree on the interface version");

	count = otserver_find_path(cells, 3, 1, 0, 0, 2, 0, steps, sizeof(steps));
	check(count == 2 && steps[0] == 1 && steps[1] == 1, "otserver_find_path walks east twice");

	count = otserver_find_path_7_6(cells, 3, 1, 0, 0, 2, 0, steps, sizeof(steps));
	check(count == 2, "otserver_find_path_7_6 finds the same route");

	count = otserver_find_path(cells, 3, 1, 0, 0, 2, 0, steps, 1);
	check(count == OTSERVER_ERR_BUFFER_TOO_SMALL, "a small buffer is refused");

	count = otserver_find_path(NULL, 3, 1, 0, 0, 2, 0, steps, sizeof(steps));
	check(count == OTSERVER_ERR_INVALID_ARGUMENT, "a null grid is refused");

	if(failures == 0){
		printf("C interface: ok\n");
	}
	return failures;
}
