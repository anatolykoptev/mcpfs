# Modified in OxMCP.
CARGO ?= cargo
UNAME := $(shell uname -s)
.PHONY: fmt lint test test-live preflight

fmt: ; $(CARGO) fmt --all -- --check
lint: ; $(CARGO) clippy --workspace --all-targets --locked -- -D warnings
test: ; $(CARGO) test --workspace --locked
test-live:
ifeq ($(UNAME),Linux)
	$(CARGO) test --locked -p oxmcp --test linux_mount -- --ignored
else ifeq ($(UNAME),Darwin)
	$(CARGO) test --locked -p oxmcp --test macos_mount -- --ignored
endif
preflight: fmt lint test test-live
