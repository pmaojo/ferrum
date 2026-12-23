# Do agents do better with Ferrum?

Two tasks, each done three times with Ferrum and vord available and three
times with only cargo, Clippy and tests. The prompts differ only in the
paragraph that points to the tools. All twelve agents ran the same small model.

- `audit/`: find the defects. `truth.md` lists the 16 that were planted,
  written before any run. Reports were scored by hand without knowing the group.
- `write/`: implement `SPEC.md`. `hidden.rs` holds 12 tests the agents did not
  see; `reference.rs` passes them. Each crate was tested three times.

Copy a task out of this repository before running it, so that the agent cannot
see the answers.

## Results, 23 December 2026

| | Without | With |
|---|---|---|
| Defects found, of 16 | 14, 15, 16 | 15, 16, 16 |
| Correct code reported as a defect | 0 | 0 |
| Hidden tests passed, of 12 | 12, 12, 12 | 12, 12, 12 |
| Mean tokens, audit | 81,800 | 88,300 |
| Mean tokens, write | 97,800 | 105,600 |
| Mean time, audit | 53 s | 65 s |
| Mean time, write | 149 s | 155 s |

There is no measurable benefit here, at about 8% more tokens. Both groups are
at or near the maximum score, so these tasks are too easy to tell them apart.
With three runs per group, only a large difference would show anyway.

`ferrum check` alone points at 6 of the 16 defects (4, 7, 9, 14, 15 and 16).
Every agent found those six, with or without it. It also reports one false
positive: vord's `rust:lock-held-across-await` in `Outbox::send_next`, where the
guard is dropped before the await. No agent repeated it.

Not covered: code too large to read whole, long sessions, other models, and
generating code from a graph.

`results/` has the audit reports. k2, k3 and k6 had Ferrum.
