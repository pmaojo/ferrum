.PHONY: build install run fmt clean
.PHONY: typeshare-project

# ── Core ────────────────────────────────────────────────────────────────────
# The CLI binary lives in apps/cli, so every cargo invocation names the package:
# the workspace root is a library-only package and has no bin target.
build:
	cargo build -p ferrum-cli

install:
	cargo install --path apps/cli

# Compiles the bundled example into projects/example (gitignored) so generated
# output never lands in the repository root.
run:
	cargo run -p ferrum-cli -- compile gen/users.yaml --output projects/example

fmt:
	cargo fmt

clean:
	cargo clean

# Exports the shared Rust models of a generated project to TypeScript.
# Usage: make typeshare-project PROJECT=my-app
typeshare-project:
	typeshare --lang=typescript --output-folder projects/$(PROJECT)/frontend/src/types projects/$(PROJECT)/shared-models
