# Shayna's old tests. They are experiments with a main(), not a suite: most print
# something for a person to look at, so `make test` only checks they still compile.

ROOT := $(abspath $(dir $(lastword $(MAKEFILE_LIST)))/..)
OUT  := $(ROOT)/build/shared

ifeq ($(origin CC),default)
CC := gcc
endif

INCLUDES := -Isrc/c -I$(ROOT)/arena/src/c -I$(ROOT)/exhibits/cpu/src/c/unused
LIBS     := -ljson-c -lm

COMPILES := testcolor testgeneric stackframe test_i3block_click_json test_pangov1

.PHONY: test again
test: $(addprefix $(OUT)/,$(COMPILES))
	@echo 'These have outlived the code they were testing, and are here to be read:'
	@echo '  pango2         includes a pango2.h that is gone'
	@echo '  pt             uses a pango.h between the retired one and the current one'
	@echo '  testblock      has a function signature pasted in as a call'
	@echo '  testbraille    calls braille_inline_chart, which braille.h no longer has'

# Most of what they compile is in headers, so they are compiled every time.
again:
$(addprefix $(OUT)/,$(COMPILES)): $(OUT)/%: tests/c/%.c again
	@mkdir -p $(@D)
	$(CC) -g -w -DJSON_MACROS= $(EXTRA) $(INCLUDES) $< -o $@ $(LIBS)

# This one wants the string builder from the retired pango.h.
$(OUT)/test_pangov1: EXTRA := -Isrc/c/unused

# This one includes ../src/include/i3bar.h, so give it back the old floor plan.
$(OUT)/test_i3block_click_json: EXTRA := -I$(OUT)/old/tests
$(OUT)/test_i3block_click_json: | $(OUT)/old/src/include
$(OUT)/old/src/include:
	@mkdir -p $(OUT)/old/src $(OUT)/old/tests
	@ln -sfn $(ROOT)/shared/src/c $@
