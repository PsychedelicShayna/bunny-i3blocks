# The rules every room shares. A room's Makefile says what it is made of:
#
#   NAME        the block, and the name of the binary
#   IMPLS       the versions that can be built (c, rs, py), the default first
#   C_LIBS      libraries for the C version
#   C_FLAGS     extra compiler flags for the C version
#   PRIVATE     yes, when the C version reads coordinates from private.h
#   RS_FEATURES Cargo features for the Rust version
#   RS_BIN      the Cargo binary, when it is not called NAME
#   PY_SCRIPT   the script, for a Python version
#   BLOCK_HELPER a script the block runs, installed beside it

ROOT := $(abspath $(dir $(lastword $(MAKEFILE_LIST)))/..)
OUT  := $(ROOT)/build
WORK := $(ROOT)/shared/src/c

IMPL      ?= $(firstword $(IMPLS))
BUILD     ?= debug
RS_BIN    ?= $(NAME)
CARGO     ?= cargo
INSTALL   ?= install
BLOCK_DIR ?= $(HOME)/.config/i3blocks/blocks

ifeq ($(filter $(IMPL),$(IMPLS)),)
$(error $(NAME) has no '$(IMPL)' version. It comes in: $(IMPLS))
endif

ifeq ($(origin CC),default)
CC := gcc
endif

# Shayna's warning flags, exactly as the original Makefile had them.
CFLAGS += -Wall -Wextra -Wpedantic
ifeq ($(CC),clang)
CFLAGS += -Wshadow -Warray-bounds -Wnull-dereference
CFLAGS += -Wconversion -Wsign-conversion -Wfloat-equal
CFLAGS += -Wformat -Wundef -Wcast-align
CFLAGS += -Wvla -Wimplicit-fallthrough
DEBUG_FLAGS := -Og -g
else
CFLAGS += -Wuninitialized -Wshadow -Warray-bounds=2 -Wnull-dereference
CFLAGS += -Wstringop-overflow=2 -Wstrict-prototypes -Wconversion
CFLAGS += -Wsign-conversion -Wfloat-equal -Wformat=2
CFLAGS += -Wundef -Wcast-align
DEBUG_FLAGS := -O0 -g
endif
CFLAGS += $(if $(filter release,$(BUILD)),-O3,$(DEBUG_FLAGS))

# color.h includes common.h before i3bar.h gets to define JSON_MACROS, and the
# include guard makes that final. Defining it here gives i3bar.h its macros
# without touching the C.
NEEDED := -I$(WORK) -DJSON_MACROS= -DUSLEEPFOR=1000000

.PHONY: all build install
all: build
build: $(OUT)/$(IMPL)/$(NAME)

# Copied under another name first, so that two rooms building at once never see
# half a file.
$(WORK)/private.h:
	@cp $@.example $@.$$$$ && mv $@.$$$$ $@
	@echo 'No private.h yet, so here is the example, set to Null Island. For your own weather, edit $@.'

# How the C was compiled last time. It only changes when the command does, so that
# BUILD=release after a debug build compiles again.
HOW := $(OUT)/how/$(NAME)
.PHONY: how
how:
$(HOW): how
	@mkdir -p $(@D)
	@printf '%s\n' '$(subst ','\'',$(CC) $(NEEDED) $(CPPFLAGS) $(CFLAGS) $(C_FLAGS) $(LDFLAGS) $(C_LIBS))' > $@.$$$$; \
	if cmp -s $@.$$$$ $@; then rm $@.$$$$; else mv $@.$$$$ $@; fi

$(OUT)/c/$(NAME): src/c/$(NAME).c $(filter-out $(WORK)/private.h,$(wildcard $(WORK)/*.h $(WORK)/color/*.h $(WORK)/color/palettes/*.h)) $(if $(PRIVATE),$(WORK)/private.h) $(HOW)
	@mkdir -p $(@D)
	$(CC) $(NEEDED) $(CPPFLAGS) $(CFLAGS) $(C_FLAGS) $< -o $@.$$$$ $(LDFLAGS) $(C_LIBS) && mv $@.$$$$ $@

# Cargo knows better than make what is out of date.
.PHONY: $(OUT)/rs/$(NAME)
$(OUT)/rs/$(NAME):
	$(CARGO) build --release --manifest-path $(ROOT)/Cargo.toml --no-default-features \
		$(if $(RS_FEATURES),--features $(RS_FEATURES)) --bin $(RS_BIN)
	@$(INSTALL) -Dm0755 $${CARGO_TARGET_DIR:-$(ROOT)/target}/release/$(RS_BIN) $@

# Without a #! line the shell runs the script itself, and `import math` turns out
# to be ImageMagick asking for a screenshot. Add the line to the copy if needed.
$(OUT)/py/$(NAME): $(PY_SCRIPT)
	@mkdir -p $(@D)
	@{ head -c 2 $< | grep -q '#!' || echo '#!/usr/bin/env python3'; cat $<; } > $@
	@chmod 0755 $@

install: build
	$(INSTALL) -Dm0755 $(OUT)/$(IMPL)/$(NAME) $(BLOCK_DIR)/$(NAME)
	$(if $(BLOCK_HELPER),$(INSTALL) -Dm0755 $(BLOCK_HELPER) $(BLOCK_DIR)/$(notdir $(BLOCK_HELPER)))
