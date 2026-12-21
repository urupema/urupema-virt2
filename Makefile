ROOT := $(abspath $(dir $(lastword $(MAKEFILE_LIST))))
BUILD_DIR ?= $(ROOT)/build/qemu
NINJA ?= ninja
QEMU_CONFIGURE_ARGS ?=

.DEFAULT_GOAL := help
.PHONY: help configure build check install clean distclean layout-check

help:
	@printf '%s\n' \
	  'configure  Configure QEMU out of tree (QEMU_CONFIGURE_ARGS="...")' \
	  'build      Build QEMU with Ninja' \
	  'check      Run the configured QEMU test suite' \
	  'install    Install into the configured prefix' \
	  'clean      Clean build outputs' \
	  'distclean  Remove the configured build directory' \
	  'layout-check Verify repository wrappers and source links'

configure:
	QEMU_BUILD_DIR="$(BUILD_DIR)" "$(ROOT)/configure" $(QEMU_CONFIGURE_ARGS)

build:
	$(NINJA) -C "$(BUILD_DIR)"

check:
	$(NINJA) -C "$(BUILD_DIR)" check

install:
	$(NINJA) -C "$(BUILD_DIR)" install

clean:
	@if test -f "$(BUILD_DIR)/build.ninja"; then \
	  $(NINJA) -C "$(BUILD_DIR)" clean; \
	fi

distclean:
	rm -rf -- "$(BUILD_DIR)"

layout-check:
	"$(ROOT)/tests/check-layout.sh"
	"$(ROOT)/tests/check-submodule-paths.sh"
