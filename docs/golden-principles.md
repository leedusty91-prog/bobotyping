# Golden Principles

Mechanical rules that apply universally across the project. Non-negotiable.

---

## Code

- **Validate at boundaries, trust internals.** Validate user input, asset paths, and config files.
- **Prefer shared utilities over hand-rolled helpers.** Check existing utils before writing a new helper.
- **Keep files < 500 LOC.** Split when approaching the limit.
- **Structured logging only.** No `console.log` or `print()` in committed code.
- **No magic numbers or strings.** Use named constants for animation timing and dimensions.
- **Keystroke Privacy.** Never store or transmit keystroke data.

## Process

- **Plans before implementation.** Multi-step work requires a plan in `docs/plans/`.
- **Docs before code.** Read relevant docs before coding. Update them after.
- **Tests prove behavior.** Every feature has tests. Every bug fix has a regression test.
- **Conventional Commits.** `feat|fix|refactor|build|ci|chore|docs|style|perf|test: description`

## Quality

- **Quality score must not regress.** Check `docs/quality-score.md` after changes.
- **Tech debt gets tracked.** New debt → entry in `docs/tech-debt-tracker.md`.

## Project-Specific

- **Animation Performance.** Animations must be non-blocking to the UI thread.
- **Asset Fallbacks.** Always provide a default asset if custom ones are missing or corrupt.
