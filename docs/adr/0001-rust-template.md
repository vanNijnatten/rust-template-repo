# ADR 0001: Turn the Python template into a Rust template

## Status

Accepted, 2026-12-15

## Context

This repository started as a copy of the Python Template Repo: a uv project with ruff,
mypy, bandit, radon, pytest, pre-commit, a Python dev container, a smoke-test CI
workflow with a Terraform job, and Spec Kit for spec-driven work.

We want the same starting point for Rust projects. Rust developers should get an
*equivalent* experience, built with the tools the Rust community uses, not a literal
copy of the Python tooling. We also want release and update automation that the Python
template never had.

The full analysis lived in the feature folder `specs/001-rust-template-migration/`,
which is not committed (`specs/` is git-ignored). This record keeps the decisions.

## Decision

Replace the Python project with a single Cargo package (library + thin binary) and the
tools below. Research ids (R-xx) refer to the feature's research notes.

| Id | Area | Decision |
|----|------|----------|
| R-01 | Toolchain | Rust stable 1.100.1, edition 2024, pinned in `rust-toolchain.toml` (rustfmt, clippy, llvm-tools-preview) |
| R-02 | Layout | One package: `src/lib.rs` (logic), `src/main.rs` (wiring), `tests/` |
| R-03 | Runtime crates | clap (derive), thiserror (library errors), anyhow (binary), tracing + tracing-subscriber |
| R-04 | Formatting | rustfmt defaults (width 100) |
| R-05 | Lints | clippy `all` + `pedantic`, `-D warnings`; complexity 15 and length 50 thresholds; `missing_docs`; `unsafe_code = "forbid"` |
| R-06 | CI toolchain | `actions-rust-lang/setup-rust-toolchain` (matchers, cache); tools via `taiki-e/install-action` |
| R-07 | Dependency scan | cargo-deny: advisories (vulnerable, unmaintained, yanked), bans, sources; no license checks |
| R-08 | Secret scan | gitleaks in a hook and in CI. install-action does not ship gitleaks, so CI downloads the pinned release and verifies its checksum |
| R-09 | Tests | Built-in harness only; cargo-nextest runner (per-test processes); `#[ignore = "slow: …"]`; doctests via `cargo test --doc` |
| R-10 | Coverage | cargo-llvm-cov with nextest, 80% line gate, summary in the CI run |
| R-11 | CI shape | Same `smoke_test.yaml` shape: changes filter, repository checks, static analysis, smoke test, Terraform job |
| R-12 | Hooks | prek (native, pre-commit compatible): built-in file hooks plus local system hooks for cargo, gitleaks, typos, zizmor, Terraform |
| R-13 | Dev container | `devcontainers/rust:1`, binstalled pinned tools, gitleaks with checksum, Terraform and gh features, uv only for Spec Kit; rust-analyzer + CodeLLDB |
| R-14 | Pinning | Every tool version pinned; actions pinned to commit SHAs; version table in `docs/CONTRIBUTING.md` |
| R-15 | Python removal | Python files and ignore entries removed; Spec Kit CLI via `uv tool install specify-cli` |
| R-16 | Records | This ADR |
| R-17 | Release PRs | release-plz (`git_only`, tags on, GitHub Releases left to cargo-dist, changelog on); cargo-semver-checks in CI, blocking only on the release PR |
| R-18 | Release binaries | cargo-dist: 5 targets, shell and PowerShell installers, SHA-pinned generated workflow; `dist = true` because the package is `publish = false` |
| R-19 | Updates | Dependabot weekly, grouped: cargo, github-actions, devcontainers, rust-toolchain |
| R-20 | Spelling | typos |
| R-21 | Unused deps | cargo-shear |
| R-22 | Workflow security | zizmor (offline audits); exceptions only for the generated `release.yml`, each with a reason |
| R-23 | Commits | Conventional Commits; PR titles used for squash merges |

### Feature mapping

Every capability of the Python template and what it became.

| Capability | Python form | Outcome | Rust form |
|------------|-------------|---------|-----------|
| Language version pin | `.python-version`, `requires-python` | equivalent | `rust-toolchain.toml`, `rust-version` (R-01) |
| Package metadata and version | `pyproject.toml` `[project]` | equivalent | `Cargo.toml` `[package]`, version 0.1.0 |
| Lockfile | `uv.lock` | equivalent | `Cargo.lock` (committed) |
| Package manager pin | `[tool.uv] required-version` | adapted | Cargo comes with the pinned toolchain |
| Library + entry point | `__init__.py` exports `main`, `project.scripts` | equivalent | `src/lib.rs` + `src/main.rs` (R-02) |
| Runtime libraries | typer, rich, textual, pandas, pyyaml | adapted | clap, thiserror, anyhow, tracing (user decision B, R-03) |
| Formatter | ruff format | equivalent | rustfmt (R-04) |
| Linter | ruff check | equivalent | clippy, warnings as errors (R-05) |
| Type checker | mypy | dropped | The compiler checks types |
| Security scan | bandit (code) | adapted | cargo-deny on dependencies, plus `unsafe_code = "forbid"` (R-07) |
| Complexity report | radon (report only) | adapted | Clippy complexity and length lints, failing (R-05) |
| Secret scan | none | new | gitleaks (constitution Quality Gates, R-08) |
| Test runner | pytest, strict markers | equivalent | cargo-nextest; tests written with the built-in harness (R-09) |
| Slow-test marker | `@pytest.mark.slow` | equivalent | `#[ignore = "slow: …"]` |
| Marker registry | `[tool.pytest] markers` | dropped | Not needed: `#[ignore]` takes a reason string |
| Fixture | `@pytest.fixture` | adapted | Helper function in the test module |
| Mocking | pytest-mock | adapted | An injected `impl Write` as the test double |
| Parameterized test | `@pytest.mark.parametrize` | dropped | Would need an extra crate (spec FR-007) |
| Expected failure | `pytest.raises` | equivalent | `#[should_panic(expected = …)]`, `Result` assertions |
| Import-isolation test | `tests/test_imports.py` | dropped | The compiler checks module structure; Rust imports have no side effects |
| Doctests | `--doctest-modules` | equivalent | Rustdoc examples run by `cargo test` |
| Coverage in CI summary | pytest-cov markdown | equivalent | `cargo llvm-cov nextest`, 80% gate (R-10) |
| CI workflow | `smoke_test.yaml` | equivalent | Same file and shape, Rust jobs (R-11) |
| Terraform checks | CI job + pre-commit hooks | equivalent | Unchanged (hooks now run by prek) |
| Pre-commit hooks | pre-commit (Python): ruff, mypy, terraform | adapted | prek (native): built-in file hooks, rustfmt, clippy, gitleaks, typos, zizmor, terraform (R-12) |
| Dev container | Python image + uv | equivalent | Rust image + Rust tools via binstall + terraform; uv only for Spec Kit (R-13) |
| Editor extensions and settings | Python, Ruff, … | adapted | rust-analyzer, CodeLLDB, Even Better TOML; ruler 100 |
| Debug configuration | debugpy, `--environment dev` | adapted | CodeLLDB, `-vv` |
| Spec Kit CLI | uv dev group `specify-cli` | adapted | `uv tool install specify-cli` in the container |
| Ignore file | Python entries | adapted | `/target`; editor entries kept |
| README, contributing guide, code of conduct | Python names and uv steps | adapted | Rust names and cargo steps |
| Issue/PR templates, release notes | GitHub files | equivalent | Unchanged structure; wording only |
| License, `terraform/`, `docs/` layout | — | equivalent | Unchanged |
| ADRs | none | new | `docs/adr/0001-rust-template.md` (constitution VII) |
| Spell check | none | new | typos (R-20) |
| Unused dependency check | none | new | cargo-shear (R-21) |
| Workflow security lint | none | new | zizmor; `zizmor.yml` holds documented exceptions for the generated `release.yml` only (R-22) |
| Action pinning | version tags | adapted | Full commit SHAs + version comments; the generated `release.yml` is pinned through `[dist.github-action-commits]` (versions noted in `dist-workspace.toml`) (R-14) |
| API break check | none | new | cargo-semver-checks against the last tag (R-17) |
| Release PR + changelog | none (manual; `release.yml` notes categories) | new | release-plz, `CHANGELOG.md`, Conventional Commits (R-17, R-23) |
| Release binaries + installers | none | new | cargo-dist, 5 targets, shell/PowerShell installers (R-18) |
| Dependency updates | none | new | Dependabot: cargo, actions, devcontainers, rust-toolchain, weekly, grouped (R-19) |
| Do-not-publish marker | `Private :: Do Not Upload` classifier | equivalent | `publish = false` in `Cargo.toml` and `release-plz.toml`; `git_only` (release-plz) and `dist = true` (cargo-dist) keep releases working (R-17, R-18) |

## Alternatives

- **Copy the Python tooling one-to-one**: rejected; Rust tools (clippy, the compiler,
  cargo) already cover type checking and much of linting, and the result would not feel
  native to Rust developers.
- **Workspace with separate `core` and `cli` crates**: more structure than a template needs.
- **pre-commit**: needs Python; prek runs the same config natively.
- **`cargo test` alone**: no per-test isolation or timing; nextest gives both.
- **Renovate instead of Dependabot**: can also update the tool versions repeated across
  files, but needs an app installed. Reconsider if manual bumps become a burden.
- **release-please, cargo-release, GoReleaser**: less Cargo-aware, manual, or Go-centric.

## Consequences

- The template needs no Python apart from Spec Kit.
- About 13 dev tools instead of 6. Each is one pinned, pre-built binary, installed the
  same way locally and in CI.
- Tool versions repeat across `smoke_test.yaml`, `postCreateCommand.sh`, and the docs;
  they are bumped by hand with the checklist in `docs/CONTRIBUTING.md`.
- Release automation needs a GitHub App (or a fine-grained token) set up by the
  maintainer before it works.
- Nothing is published to crates.io.
