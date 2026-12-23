# No block uses the arena, so there is nothing to install. There is a test.

ROOT := $(abspath $(dir $(lastword $(MAKEFILE_LIST)))/..)
OUT  := $(ROOT)/build/arena
CC   ?= gcc

.PHONY: test
test: $(OUT)/mega_test
	$< > $(OUT)/mega_test.log 2>&1
	@tail -n 1 $(OUT)/mega_test.log

# The arena is a header that carries its own test suite.
$(OUT)/mega_test: src/c/arena.h tests/c/run_mega_test.c
	@mkdir -p $(@D)
	$(CC) -g -fsanitize=address,undefined -I$(ROOT)/shared/src/c -Isrc/c -DMARENA_TEST_SUITE tests/c/run_mega_test.c -o $@ -lm
