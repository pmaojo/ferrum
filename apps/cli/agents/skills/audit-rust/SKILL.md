---
name: audit-rust
description: Audit Rust code with ferrum and resolve the findings. Use after changing Rust code, when reviewing a crate, or when asked about unsafe, async, panics, effects or unused dependencies.
---

# Audit Rust code

1. Run `ferrum audit <path> --json`. It accepts a file, a crate or a workspace, and exits with an error when there are errors.
   `ferrum check <path> --json` adds the findings of vord, if it is installed: complexity, secrets, taint, architecture and other languages.
2. Resolve errors first. Each finding has `file`, `line`, `rule`, `message` and `help`.
3. Fix the cause. Only when the code is right as it stands, allow the finding on its line or the line above, with the real reason:

   ```rust
   // ferrum:allow(panicking-call): the pattern is a constant covered by a test
   ```

4. Run it again, then run `cargo clippy --all-targets` and `cargo test`.

The audit reads syntax, not types. No findings does not mean the code is correct.

## Choosing a fix

- `unsafe-without-safety`: work out why the invariants hold before writing the `// SAFETY:` comment. If you cannot, replace the `unsafe` code.
- `guard-across-await`: copy what you need out of the guard in an inner block, then await.
- `blocking-in-async`: use the runtime's version, or `spawn_blocking` for CPU-bound or library code.
- `undeclared-effect`: ask whether the crate should touch this at all. Widen `ferrum:needs` only if it should.
- `swappable-ids`: use one newtype per id, such as `struct UserId(u64);`.
- `unused-dependency`: check it is not there only to enable a feature, then remove it.
