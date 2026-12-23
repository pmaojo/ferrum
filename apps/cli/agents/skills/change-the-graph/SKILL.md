---
name: change-the-graph
description: Add or change entities, use cases, routes, jobs, policies or forms in a ferrum YAML graph and regenerate the code. Use when the shape of the application changes rather than the logic inside a function.
---

# Change the graph

1. Read `references/dsl.md` in this folder. It matches the installed version of ferrum.
2. Edit the file in `gen/`, or use a generator: `ferrum make:entity`, `make:scaffold`, `make:job`, `make:policy`, `make:resource`.
3. Run `ferrum analyze <file> --json` and remove any cycle.
4. Run `ferrum compile <file>`. A warning that a hole is no longer generated means a renamed node lost its hand-written code: restore it from version control into the new hole.
5. Implement the new holes with the `fill-holes` skill.
