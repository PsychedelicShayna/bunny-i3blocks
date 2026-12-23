# The front desk. `make` explains itself.

ROOMS := $(patsubst exhibits/%/Makefile,%,$(sort $(wildcard exhibits/*/Makefile)))

# What to take: names, or name:version. Everything by default.
BLOCKS ?= $(ROOMS)
SKIP   ?=
# The version to use when a name does not say. A piece without it uses its own.
IMPL   ?= c

CARGO     ?= cargo
BLOCK_DIR ?= $(HOME)/.config/i3blocks/blocks
# The rooms run in their own directory, so a relative path has to be settled here.
# Not every shell expands the ~ in BLOCK_DIR=~/blocks, and nobody wants a folder
# called ~.
override BLOCK_DIR := $(abspath $(patsubst ~/%,$(HOME)/%,$(BLOCK_DIR)))

versions = $(shell sed -n 's/^IMPLS *:= *//p' exhibits/$(1)/Makefile)
name     = $(firstword $(subst :, ,$(1)))
version  = $(or $(word 2,$(subst :, ,$(1))),$(filter $(IMPL),$(call versions,$(call name,$(1)))),$(firstword $(call versions,$(call name,$(1)))))

UNKNOWN := $(filter-out $(ROOMS),$(foreach b,$(BLOCKS),$(call name,$(b))) $(SKIP))
ifneq ($(UNKNOWN),)
$(error There is no room called: $(UNKNOWN). The rooms are: $(ROOMS))
endif

CHOSEN := $(foreach b,$(BLOCKS),$(if $(filter $(call name,$(b)),$(SKIP)),,$(b)))
PIECES := $(foreach b,$(CHOSEN),$(call name,$(b)).$(call version,$(b)))

.PHONY: help list build install test $(ROOMS) $(addprefix build.,$(PIECES)) $(addprefix install.,$(PIECES))
.DEFAULT_GOAL := help

help:
	@printf '%s\n' \
		'make list                              Every piece and the versions it comes in' \
		'make cpu                               Build one piece' \
		'make cpu IMPL=rs                       The same piece, in Rust' \
		'make build BLOCKS="cpu:c volume:rs"    Build a selection, choosing the version of each' \
		'make build SKIP="gpu eva"              Build everything except these' \
		'make install ...                       The same choices, then copy them to BLOCK_DIR' \
		'make test                              Run the tests. SKIP=gpu does without the NVIDIA library' \
		'' \
		'Builds go to build/<version>/<name>. Delete build/ and target/ to start over.' \
		'BLOCK_DIR is $(BLOCK_DIR)' \
		'BUILD=release turns on optimisation for the C.'

list:
	@$(foreach r,$(ROOMS),printf '%-14s %s\n' '$(r)' '$(call versions,$(r))';)

build:   $(addprefix build.,$(PIECES))
install: $(addprefix install.,$(PIECES))

$(addprefix build.,$(PIECES)): build.%:
	@$(MAKE) --no-print-directory -C exhibits/$(basename $*) build IMPL=$(patsubst .%,%,$(suffix $*))

# Built first by the rule above, so "make -j build install" compiles each piece once.
$(addprefix install.,$(PIECES)): install.%: build.%
	@$(MAKE) --no-print-directory -C exhibits/$(basename $*) install IMPL=$(patsubst .%,%,$(suffix $*)) BLOCK_DIR='$(BLOCK_DIR)'

$(ROOMS):
	@$(MAKE) --no-print-directory build BLOCKS=$@

test:
	$(CARGO) test $(if $(filter gpu,$(SKIP)),--no-default-features --features net)
	@$(MAKE) --no-print-directory -C arena test
	@$(MAKE) --no-print-directory -C shared test
	python3 gallery/test-check-excerpts.py
	python3 gallery/check-excerpts.py
