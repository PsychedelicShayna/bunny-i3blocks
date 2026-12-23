# Arena

Two hand-written C arena allocators: `src/c/arena.h` (1,062 lines) and its predecessor `src/c/arena_old.h` (465 lines), built out of boredom and used by no block.

There is nothing to install from this room. Allocations are tracked with trailing `marena_header` records linked in LIFO order so `marena_drop` can peel back the latest N allocations. `arena.h` also contains partitioning helpers and, gated behind `#ifdef MARENA_HASH_TEST`, an unfinished multithreaded SHA-256 directory walker.

`align_mugepow2`, the DeadBeef Code Cafe sentinels, and `Megumins` hang in [`gallery/README.md`](../gallery/README.md).

## Running the test suite

```sh
make -C arena test
```

(Also run by `make test` at the repository root.)

`arena.h` carries its own `mega_test()` suite and even includes a `main()` at the bottom to run it under `#ifndef COMPILED_AS_C_TU`. Two hundred lines earlier, the same header unconditionally defines `COMPILED_AS_C_TU`, locking its own entry point out. [`tests/c/run_mega_test.c`](tests/c/run_mega_test.c) is a small runner added for this repository (not Shayna's) that includes `arena.h` and calls `mega_test()`.

The Makefile builds it with `-fsanitize=address,undefined` and `-DMARENA_TEST_SUITE`. It passes under both sanitizers.

## Original tests

Three earlier tests remain in `tests/c/` for reading; none compile against the current `arena.h`: `test_arena.c` expects an older `arena->offset` and `marena_free(&arena)` API, `test_arena_old.c` uses the older `marmalloc` / `marlloc` names, of which `arena_old.h` keeps only traces, and `therad_test.c` includes `arena_v0.5.c`, which is gone.

## On the wall

### `if(non_zero)`
*Three lines in `marena_alloc`, and nine lines in `mega_test`.*

When the caller passes `non_zero = true`, `marena_alloc` fills the new block with zeroes. The test suite then asks for sixteen `non_zero` allocations and checks every single byte to make sure it stayed zero.

[`arena/src/c/arena.h:218-220`](src/c/arena.h#L218-L220) · committed 2025-12-31 to 2026-01-07

```c
    if(non_zero) {
        memset(ret, 0, new_mem_size);
    }
```

[`arena/src/c/arena.h:711-719`](src/c/arena.h#L711-L719) · committed 2026-01-07

```c
    /* Re-allocate some and exercise non_zero */
    for(int i = 0; i < 16; ++i) {
        void* p = marena_alloc(a, 64, 16, true);
        assert(p != NULL);
        /* should be zeroed */
        for(int b = 0; b < 64; ++b) {
            assert(((unsigned char*)p)[b] == 0);
        }
    }
```
