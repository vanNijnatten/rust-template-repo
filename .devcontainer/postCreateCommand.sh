#!/usr/bin/env bash
# Sets up the dev container after creation: Rust toolchain, pinned dev tools, Spec Kit,
# and the git hook. Keep versions in sync with .github/workflows/smoke_test.yaml `env`
# and the "Tool versions" table in docs/CONTRIBUTING.md.
set -euo pipefail

CARGO_BINSTALL_VERSION=1.30.0
PREK_VERSION=0.6.1
CARGO_NEXTEST_VERSION=0.9.154
CARGO_LLVM_COV_VERSION=0.9.4
CARGO_DENY_VERSION=0.22.3
CARGO_SHEAR_VERSION=1.14.1
CARGO_SEMVER_CHECKS_VERSION=0.52.0
TYPOS_VERSION=1.53.0
ZIZMOR_VERSION=1.33.1
RELEASE_PLZ_VERSION=0.5.0
CARGO_DIST_VERSION=0.34.0
GITLEAKS_VERSION=8.30.1

# 1. Install the toolchain pinned in rust-toolchain.toml.
rustup show

# 2. cargo-binstall, from its official installer at the pinned version.
curl -L --proto '=https' --tlsv1.2 -sSf \
    "https://raw.githubusercontent.com/cargo-bins/cargo-binstall/v${CARGO_BINSTALL_VERSION}/install-from-binstall-release.sh" \
    | BINSTALL_VERSION="${CARGO_BINSTALL_VERSION}" bash

# 3. Pre-built, pinned dev tools.
cargo binstall --no-confirm --locked \
    "prek@${PREK_VERSION}" \
    "cargo-nextest@${CARGO_NEXTEST_VERSION}" \
    "cargo-llvm-cov@${CARGO_LLVM_COV_VERSION}" \
    "cargo-deny@${CARGO_DENY_VERSION}" \
    "cargo-shear@${CARGO_SHEAR_VERSION}" \
    "cargo-semver-checks@${CARGO_SEMVER_CHECKS_VERSION}" \
    "typos-cli@${TYPOS_VERSION}" \
    "zizmor@${ZIZMOR_VERSION}" \
    "release-plz@${RELEASE_PLZ_VERSION}" \
    "cargo-dist@${CARGO_DIST_VERSION}"

# 4. gitleaks (a Go tool, not a crate): pinned release, verified against its checksums.
case "$(uname -m)" in
    x86_64) gitleaks_arch=x64 ;;
    aarch64 | arm64) gitleaks_arch=arm64 ;;
    *) echo "Unsupported architecture for gitleaks: $(uname -m)" >&2; exit 1 ;;
esac
gitleaks_base="https://github.com/gitleaks/gitleaks/releases/download/v${GITLEAKS_VERSION}"
gitleaks_archive="gitleaks_${GITLEAKS_VERSION}_linux_${gitleaks_arch}.tar.gz"
gitleaks_tmp="$(mktemp -d)"
curl -sSfL -o "${gitleaks_tmp}/${gitleaks_archive}" "${gitleaks_base}/${gitleaks_archive}"
curl -sSfL -o "${gitleaks_tmp}/checksums.txt" "${gitleaks_base}/gitleaks_${GITLEAKS_VERSION}_checksums.txt"
(cd "${gitleaks_tmp}" && grep " ${gitleaks_archive}\$" checksums.txt | sha256sum -c -)
mkdir -p "${HOME}/.local/bin"
tar -xzf "${gitleaks_tmp}/${gitleaks_archive}" -C "${HOME}/.local/bin" gitleaks
rm -rf "${gitleaks_tmp}"

# 5. Spec Kit, the only Python tool in this container.
uv tool install specify-cli

# 6. Run the hooks on every commit.
prek install
