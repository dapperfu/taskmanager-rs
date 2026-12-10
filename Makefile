.PHONY: all build check test test-gui test-live bench deb test-package clean \
	strictdoc-init strictdoc-generate strictdoc-validate strictdoc-export strictdoc-serve strictdoc-tree strictdoc-help

STRICTDOC ?= strictdoc
CARGO ?= cargo

all: build

build:
	$(CARGO) build --locked --release

check:
	$(CARGO) fmt --all -- --check
	$(CARGO) clippy --locked --all-targets -- -D warnings

test:
	$(CARGO) test --locked --offline --lib --bins --tests -- --skip live_

test-gui:
	$(CARGO) test --locked --test ui_interactions -- --nocapture

test-live:
	$(CARGO) test --locked --test live_linux -- --ignored --nocapture --test-threads=1

bench:
	$(CARGO) bench --locked --bench snapshots

deb:
	bash packaging/build-deb.sh

test-package:
	bash packaging/test-deb.sh

clean:
	$(CARGO) clean
	rm -rf dist build

strictdoc-init:
	@echo "reqs/ already exists"

strictdoc-generate strictdoc-export strictdoc-validate:
	$(STRICTDOC) export reqs --output-dir build/sdoc --no-parallelization
	rm -rf reqs/html
	mv build/sdoc/html reqs/html

strictdoc-serve:
	$(STRICTDOC) server .

strictdoc-tree:
	@find reqs -name '*.sdoc' -print

strictdoc-help:
	$(STRICTDOC) --help
