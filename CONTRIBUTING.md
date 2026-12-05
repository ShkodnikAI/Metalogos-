# Contributing to Metalogos

Thank you for your interest in contributing to Metalogos! This document provides guidelines and instructions for contributing to the project.

## Table of Contents

- [Code of Conduct](#code-of-conduct)
- [Your First PR — the Good-First-Issue Lane](#your-first-pr--the-good-first-issue-lane)
- [Getting Started](#getting-started)
- [How to Contribute](#how-to-contribute)
- [Development Workflow](#development-workflow)
- [Coding Standards](#coding-standards)
- [Commit Message Guidelines](#commit-message-guidelines)
- [Pull Request Process](#pull-request-process)
- [Maintainers and the Supply-Chain Perimeter](#maintainers-and-the-supply-chain-perimeter)
- [Reporting Bugs](#reporting-bugs)
- [Requesting Features](#requesting-features)
- [Security Issues](#security-issues)
- [Licensing](#licensing)

## Code of Conduct

This project and everyone participating in it is governed by our [Code of Conduct](CODE_OF_CONDUCT.md). By participating, you are expected to uphold this code.

## Your First PR — the Good-First-Issue Lane

The project runs a deliberate first-PR pool for incoming contributors and the incoming second maintainer (the authority document: [`docs/maintainers.md`](docs/maintainers.md), naryad №471). Every task in the pool carries the `good-first-issue` label and is written to be self-contained: a narrow docs/tests perimeter, a reproducible check you can run before you commit, explicit acceptance criteria, and an honest boundary of what the task does NOT touch.

**The current pool (nine tasks):** the examples golden sidecars (`#951`), the book syntax page freshness (`#952`), the tutorial + stdlib pages freshness (`#953`), the doc-tests.md command walk (`#954`), the testing-evidence.md citations (`#955`), the risk-review-checklist links (`#956`), the CONTRIBUTING first-PR command walk (`#957`), the AGENTS.md §1 self-verification (`#958`), and the PLAN-SUMMARY/REALITY hand-written counts (`#959`). (The pool is re-filled by the upkeep rule — the closed position obligates a re-open; the live list always wins over this line.)

**The path (fork → branch → CI → PR → report):**

1. Comment on the issue you take — it gets assigned to you (one task per person at a time).
2. Fork, clone, branch (the workflow below; any branch name — the pool tasks are small).
3. Run the task's reproducible check from the issue, make the change, and run the local gates that apply (`cargo fmt -- --check`, `cargo clippy`, the task's own commands).
4. Open the PR with `Closes #NNN` in the body, and put the REASON LINE per changed file in the description — the repo's discipline is that every movement is reasoned, never silent.
5. CI runs the full blocking suite; green is the merge gate. Address the review; the maintainer merges.

**The health metric.** The pool is measured by the **time to the first merge**: the wall-clock time from the issue claim (the comment in step 1) to the merge of the first PR. The maintainer records it per newcomer in the wave reports; the honest target is days, not weeks — if the path above made it slow, the path is the bug, and the friction gets filed as an issue on the pool itself.

## Getting Started

### Prerequisites

- [Rust](https://www.rust-lang.org/tools/install) (latest stable version)
- [Cargo](https://doc.rust-lang.org/cargo/) (comes with Rust)
- [Git](https://git-scm.com/)

> **The toolchain floor (for external auditors and packagers):** the
> workspace declares `rust-version = "1.93.1"` (the MSRV contract,
> №528/№555). rustc **≥ 1.93.1 is mandatory**: an older toolchain
> refuses to parse the manifest — that refusal IS the contract working,
> not a build breakage, so do not file "does not compile" against a
> pre-1.93.1 toolchain. The floor is checked continuously by the
> blocking `msrv (blocking)` CI job; current stable always satisfies it.

### Building from Source

```bash
# Clone the repository
git clone https://github.com/ShkodnikAI/Metalogos-.git
cd Metalogos-

# Build the project
cargo build --release

# Run tests
cargo test

# Run the compiler
./target/release/metalogos --help
```

## How to Contribute

### Types of Contributions

We welcome the following types of contributions:

- **Bug fixes** — Fix existing issues or bugs you discover
- **Feature implementations** — Add new language features or compiler optimizations
- **Documentation** — Improve README, inline docs, or write tutorials
- **Tests** — Add unit tests, integration tests, or benchmark tests
- **Performance improvements** — Optimize the compiler or runtime
- **Security enhancements** — Improve the security model or fix vulnerabilities
- **Translations** — Translate documentation to other languages

### Before You Start

1. Check [existing issues](https://github.com/ShkodnikAI/Metalogos/issues) to avoid duplicate work
2. For significant changes, open a [discussion](https://github.com/ShkodnikAI/Metalogos/discussions) first
3. Comment on an issue you'd like to work on so we can assign it to you

## Development Workflow

### 1. Fork and Clone

```bash
git clone https://github.com/YOUR_USERNAME/Metalogos-.git
cd Metalogos-
git remote add upstream https://github.com/ShkodnikAI/Metalogos-.git
```

### 2. Create a Branch

```bash
git checkout -b feature/your-feature-name
# or
git checkout -b fix/issue-description
```

Branch naming conventions:
- `feature/` — New features
- `fix/` — Bug fixes
- `docs/` — Documentation changes
- `refactor/` — Code refactoring
- `test/` — Test additions or improvements
- `perf/` — Performance improvements
- `security/` — Security-related changes

### 3. Make Changes

- Write clean, well-documented code
- Follow our [Coding Standards](#coding-standards)
- Add or update tests as needed
- Update documentation if your changes affect the public API

### 4. Test Your Changes

```bash
# Run all tests
cargo test

# Run with the max buildable-everywhere feature set (the CI platform jobs
# run the same set). `--all-features` includes `pdf-ocr`, which requires
# the system tesseract-ocr + leptonica C libraries (naryad №265) and
# fails on a stock machine — do not use it for the local walk.
cargo test --features portable

# Check formatting
cargo fmt -- --check

# Run linter
cargo clippy -- -D warnings

# Run security audit (fetches the RustSec advisory DB — network needed
# on the first run)
cargo audit

# Build documentation
cargo doc --no-deps
```

#### The warning→error review rule (№559, the audit 02.10 M-2 + §6.3)

A change that turns a WARNING into an ERROR — a builtin spec hardening
(an arity narrowing, a new refusal class, a severity bump) — MUST be
accompanied by a run over the ENTIRE known corpus:

1. `examples/` and `self-host/` (they run in the corpus tests), and
2. the committed call-shape snapshot
   `scripts/ci/office_call_shapes.txt` — the corpus contract with the
   language, checked continuously by the blocking
   `registry-arity-check (blocking)` CI job through
   `scripts/ci/registry_vs_corpus.py` (every registry-bound pair must be
   accepted by the registry's arity spec; a divergence names the builtin
   and the arity and fails the merge).

The respond_html lesson: the office corpus was not run when the №523
spec hardened, and a USER caught the regression. The snapshot carries no
code and no query strings — only `name|argc|count` triples (the №559
privacy boundary); the office snapshot is handed in by the owner with
the same one-liner: `rg -o '<pattern>' corpus/ | python3
scripts/ci/extract_call_shapes.py - --out office_snapshot.txt`.

### 5. Commit

Follow our [Commit Message Guidelines](#commit-message-guidelines).

```bash
git add .
git commit -m "feat(parser): add support for generic type constraints"
```

If the change is *substantially AI-authored* (≥ 50% of the substantive
lines by the AI executor — the operational rule in
[`docs/AI_USAGE.md`](docs/AI_USAGE.md), №1054), the subject carries the
model tag: `git commit -m "feat(parser): … [model:<id>]"`. The
`ai-model-subject-gate` blocking job refuses naryad-form subjects without
the tag.

### 6. Push and Create Pull Request

```bash
git push origin feature/your-feature-name
```

Then open a Pull Request on GitHub.

## Coding Standards

### Rust Style

- Follow the [Rust API Guidelines](https://rust-lang.github.io/api-guidelines/)
- Use `rustfmt` for formatting: `cargo fmt`
- Use `clippy` for linting: `cargo clippy`
- Maximum line length: 100 characters
- Use meaningful variable and function names

### Documentation

- All public APIs must have doc comments (`///`)
- Use examples in doc comments where helpful
- Keep README.md up to date
- **English only.** Per the owner directive (2026-09-17), all repository
  documentation is written in technical English. Every new CHANGELOG entry and
  every new document (README sections, `docs/*.md`, ADRs, research reports)
  must be authored in English; Cyrillic is allowed only inside code examples
  and test fixtures where it is content (string literals, identifier-support
  demos), not documentation language. The rule is enforced mechanically by
  `tests/docs_language_lint.rs`. Fixed terminology: *naryad* («наряд»),
  *dispatch* («диспатч»).

### Testing

- All new features must include tests
- Aim for >80% code coverage
- Write both unit tests and integration tests
- Use property-based testing where applicable

### Security

- Follow secure coding practices
- Never commit secrets, API keys, or passwords
- Report security issues privately (see [Security Issues](#security-issues))

## Commit Message Guidelines

We follow [Conventional Commits](https://www.conventionalcommits.org/):

```
<type>(<scope>): <description>

[optional body]

[optional footer(s)]
```

### Types

- `feat` — New feature
- `fix` — Bug fix
- `docs` — Documentation only
- `style` — Formatting, missing semicolons, etc. (no code change)
- `refactor` — Code refactoring
- `perf` — Performance improvement
- `test` — Adding or correcting tests
- `chore` — Build process, dependencies, etc.
- `security` — Security fix

### Examples

```
feat(compiler): add type inference for polymorphic functions

Implements Hindley-Milner type inference algorithm for generic
function calls. This enables automatic type deduction without
explicit annotations in most cases.

Closes #123
```

```
fix(parser): resolve ambiguity in nested block expressions

Previously, nested blocks with implicit returns caused incorrect
AST generation. This fix ensures proper scoping of block-level
expressions.

Fixes #456
```

## Pull Request Process

1. **Open a PR** with a clear title and description
2. **Link related issues** using keywords (`Fixes #123`, `Closes #456`)
3. **Ensure CI passes** — All GitHub Actions checks must be green
4. **Request review** from maintainers
5. **Address feedback** — Make requested changes and push updates
6. **Squash commits** if requested (maintainers may do this on merge)
7. **Merge** — Only maintainers can merge PRs

**The squash-body rule** (naryad №587, audit d63cc1d X-5): the PR description
becomes the squash-commit body — it must describe THIS PR's naryad only. When a
PR is branched off another naryad's branch, the inherited description travels
into the squash and the change gets attributed to the wrong naryad when the
history is read by commit bodies (the b678def precedent). The
`Naryad numbering (blocking)` job fails a PR whose body carries another
naryad's bullet/heading claim (`* Наряд №M …` with M ≠ the title's number);
prose mentions of other naryads (precedents, mirrors, run reports) stay legal.

### PR Checklist

- [ ] Code compiles without warnings
- [ ] All tests pass (`cargo test`)
- [ ] Code is formatted (`cargo fmt`)
- [ ] Clippy is clean (`cargo clippy`)
- [ ] Documentation is updated
- [ ] Commit messages follow conventions
- [ ] PR description explains what and why

## Reporting Bugs

### Before Reporting

- Search [existing issues](https://github.com/ShkodnikAI/Metalogos/issues) to avoid duplicates
- Check if the bug is already fixed in the latest version
- Try to isolate the bug with a minimal example

### Bug Report Template

```markdown
**Description:**
Clear description of the bug.

**Steps to Reproduce:**
1. Step one
2. Step two
3. Step three

**Expected Behavior:**
What should happen.

**Actual Behavior:**
What actually happens.

**Environment:**
- OS: [e.g., Ubuntu 22.04]
- Rust version: [e.g., 1.75.0]
- Metalogos version: [e.g., 0.3.1]

**Code Example:**
```metalogos
// Minimal code that reproduces the issue
```

**Additional Context:**
Screenshots, error messages, stack traces, etc.
```

## Requesting Features

### Feature Request Template

```markdown
**Feature Description:**
Clear description of the proposed feature.

**Motivation:**
Why is this feature needed? What problem does it solve?

**Proposed Solution:**
How should this feature work?

**Alternatives Considered:**
Other approaches you've thought about.

**Additional Context:**
Any other relevant information.
```

## Maintainers and the Supply-Chain Perimeter

The project keeps a narrow, machine-enforced review perimeter (CI, the
dependency lock, secret scanning, the threshold gates) — see
[`docs/maintainers.md`](docs/maintainers.md) for the authority document,
the veto mechanics and the onboarding steps (naryad №471).

## Security Issues

**DO NOT open a public issue for security vulnerabilities.**

Instead, email security concerns to:

📧 **security@metalogos.dev** (or create a private security advisory on GitHub)

We will:
- Acknowledge receipt within 48 hours
- Provide a timeline for the fix
- Coordinate disclosure after the fix is released

See [SECURITY.md](SECURITY.md) for our full security policy.

## Licensing

By contributing to Metalogos, you agree that your contributions will be licensed under the **MIT OR Apache-2.0** dual license.

You represent that:
- You have the right to license your contribution
- Your contribution does not violate any third-party rights
- You are not aware of any patents that your contribution may infringe

---

**Questions?** Open a [discussion](https://github.com/ShkodnikAI/Metalogos/discussions) or reach out to the maintainers.

Thank you for helping make Metalogos better! 🦀
