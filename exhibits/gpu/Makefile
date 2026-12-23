NAME  := gpu
IMPLS := c rs
# NVML has no agreed home. Set these if pkg-config does not know yours.
NVML_CFLAGS ?= $(shell pkg-config --cflags nvidia-ml 2>/dev/null)
NVML_LIBS   ?= $(shell pkg-config --libs nvidia-ml 2>/dev/null) -lnvidia-ml
C_FLAGS := $(NVML_CFLAGS)
C_LIBS := -lm -ljson-c $(NVML_LIBS)
RS_FEATURES := nvml

include ../../shared/block.mk
