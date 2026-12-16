<!-- omit in toc -->
# Contributing to Rust Template Repo

First off, thanks for taking the time to contribute! ❤️

All types of contributions are encouraged and valued. See the
[Table of Contents](#table-of-contents) for different ways to help and details about how
this project handles them. Please make sure to read the relevant section before making
your contribution. It will make it a lot easier for us maintainers and smooth out the
experience for all involved. The community looks forward to your contributions. 🎉

> And if you like the project, but just don't have time to contribute, that's fine.
There are other easy ways to support the project and show your appreciation, which we
would also be very happy about:
> - Star the project
> - Tweet about it
> - Refer this project in your project's readme
> - Mention the project at local meetups and tell your friends/colleagues

<!-- omit in toc -->
## Table of Contents

- [Code of Conduct](#code-of-conduct)
- [I Have a Question](#i-have-a-question)
- [I Want To Contribute](#i-want-to-contribute)
- [Reporting Bugs](#reporting-bugs)
- [Suggesting Enhancements](#suggesting-enhancements)
- [Your First Code Contribution](#your-first-code-contribution)
- [Improving The Documentation](#improving-the-documentation)
- [Style guides](#style-guides)
- [Commit Messages](#commit-messages)
- [Release Setup](#release-setup)
- [Join The Project Team](#join-the-project-team)


## Code of Conduct

This project and everyone participating in it is governed by the
[Rust Template Repo Code of Conduct](https://github.com/vanNijnatten/rust-template-repo-v2/blob/main/docs/CODE_OF_CONDUCT.md).
By participating, you are expected to uphold this code. Please report unacceptable
behavior to [community@vanNijnatten.dev](mailto:community@vanNijnatten.dev).


## I Have a Question

Before you ask a question, it is best to search for existing [Issues](https://github.com/vanNijnatten/rust-template-repo-v2/issues)
that might help you. In case you have found a suitable issue and still need
clarification, you can write your question in this issue. It is also advisable to search
the internet for answers first.

If you then still feel the need to ask a question and need clarification, we recommend
the following:

- Open an [Issue](https://github.com/vanNijnatten/rust-template-repo-v2/issues/new).
- Provide as much context as you can about what you're running into.
- Provide platform versions (Rust toolchain, OS, crate versions), depending on what seems relevant.

We will then take care of the issue as soon as possible.

## I Want To Contribute

> ### Legal Notice <!-- omit in toc -->
> When contributing to this project, you must agree that you have authored 100% of the
> content, that you have the necessary rights to the content and that the content you
> contribute may be provided under the project license.

### Reporting Bugs

<!-- omit in toc -->
#### Before Submitting a Bug Report

A good bug report shouldn't leave others needing to chase you up for more information.
Therefore, we ask you to investigate carefully, collect information and describe the
issue in detail in your report. Please complete the following steps in advance to help
us fix any potential bug as fast as possible.

- Make sure that you are using the latest version.
- Determine if your bug is really a bug and not an error on your side e.g. using incompatible environment components/versions (Make sure that you have read the [documentation](https://projects.vannijnatten.dev/rtp). If you are looking for support, you might want to check [this section](#i-have-a-question)).
- To see if other users have experienced (and potentially already solved) the same issue you are having, check if there is not already a bug report existing for your bug or error in the [bug tracker](https://github.com/vanNijnatten/rust-template-repo-v2/issues?q=label%3Abug).
- Also make sure to search the internet (including Stack Overflow) to see if users outside of the GitHub community have discussed the issue.
- Collect information about the bug:
- Stack trace (Traceback)
- OS, Platform and Version (Windows, Linux, macOS, x86, ARM)
- Version of the interpreter, compiler, SDK, runtime environment, package manager, depending on what seems relevant.
- Possibly your input and the output
- Can you reliably reproduce the issue? And can you also reproduce it with older versions?

<!-- omit in toc -->
#### How Do I Submit a Good Bug Report?

> You must never report security related issues, vulnerabilities or bugs including sensitive information to the issue tracker, or elsewhere in public. Instead sensitive bugs must be sent by email to [security@vannijnatten.dev](mailto:security@vannijnatten.dev).

We use GitHub issues to track bugs and errors. If you run into an issue with the project:

- Open an [Issue](https://github.com/vanNijnatten/rust-template-repo-v2/issues/new). (Since we can't be sure at this point whether it is a bug or not, we ask you not to talk about a bug yet and not to label the issue.)
- Explain the behavior you would expect and the actual behavior.
- Please provide as much context as possible and describe the *reproduction steps* that someone else can follow to recreate the issue on their own. This usually includes your code. For good bug reports you should isolate the problem and create a reduced test case.
- Provide the information you collected in the previous section.

Once it's filed:

- The project team will label the issue accordingly.
- A team member will try to reproduce the issue with your provided steps. If there are no reproduction steps or no obvious way to reproduce the issue, the team will ask you for those steps and mark the issue as `needs-repro`. Bugs with the `needs-repro` tag will not be addressed until they are reproduced.
- If the team is able to reproduce the issue, it will be marked `needs-fix`, as well as possibly other tags (such as `critical`), and the issue will be left to be [implemented by someone](#your-first-code-contribution).


### Suggesting Enhancements

This section guides you through submitting an enhancement suggestion for Rust Template Repo, **including completely new features and minor improvements to existing functionality**. Following these guidelines will help maintainers and the community to understand your suggestion and find related suggestions.

<!-- omit in toc -->
#### Before Submitting an Enhancement

- Make sure that you are using the latest version.
- Read the [documentation](https://projects.vannijnatten.dev/rtp) carefully and find out if the functionality is already covered, maybe by an individual configuration.
- Perform a [search](https://github.com/vanNijnatten/rust-template-repo-v2/issues) to see if the enhancement has already been suggested. If it has, add a comment to the existing issue instead of opening a new one.
- Find out whether your idea fits with the scope and aims of the project. It's up to you to make a strong case to convince the project's developers of the merits of this feature. Keep in mind that we want features that will be useful to the majority of our users and not just a small subset. If you're just targeting a minority of users, consider writing an add-on/plugin library.

<!-- omit in toc -->
#### How Do I Submit a Good Enhancement Suggestion?

Enhancement suggestions are tracked as [GitHub issues](https://github.com/vanNijnatten/rust-template-repo-v2/issues).

- Use a **clear and descriptive title** for the issue to identify the suggestion.
- Provide a **step-by-step description of the suggested enhancement** in as many details as possible.
- **Describe the current behavior** and **explain which behavior you expected to see instead** and why. At this point you can also tell which alternatives do not work for you.
- **Explain why this enhancement would be useful** to most Rust Template Repo users. You may also want to point out the other projects that solved it better and which could serve as inspiration.


### Your First Code Contribution

Follow the following steps to setup your development environment;

#### Setup of your local development environment

1. Install [VS Code](code.visualstudio.com).
2. Install [Git](https://git-scm.com/).
3. Install [rustup](https://rustup.rs); the pinned toolchain installs itself.
4. [Connecting to GitHub with SSH](https://docs.github.com/en/authentication/connecting-to-github-with-ssh).
5. [Add a GPG signature to your GitHub account](https://docs.github.com/en/authentication/managing-commit-signature-verification).
6. Fork the [repository](https://github.com/vanNijnatten/rust-template-repo-v2) to your account, and clone the fork to your computer.
7. Open the local repository in VS Code.
8. Install the suggested extensions in VS Code. They are listed in `.vscode/extensions.json`.
9. Open in the dev container, or install the tools in the [version table](#tool-versions) and run `prek install`.

The dev container installs everything on creation, including the git hook. Spec Kit
(`specify`) is the only tool that needs Python; the container installs it with uv.

We recommend turning on GitHub
[secret scanning push protection](https://docs.github.com/en/code-security/secret-scanning/enabling-secret-scanning-features/enabling-push-protection-for-your-repository)
for the repository and for your fork. It complements the gitleaks hook and CI check.

<!-- omit in toc -->
##### GitHub CLI token (optional)

To use `gh` inside the dev container without logging in each time:

1. Create a [fine-grained personal access token](https://github.com/settings/personal-access-tokens/new)
   limited to this repository, with these permissions:
   - Metadata, Actions, and Commit statuses: read;
   - Pull requests: read and write;
   - Contents and Workflows: write, only if you push from the container.
2. Set it as `GH_TOKEN` in your host environment.
3. Rebuild the container. It passes `GH_TOKEN` through to `gh`.

Never commit the token.

#### Pickup an issue
<!-- TODO -->

#### Testing

Build and run:

```bash
cargo build --locked                              # no warnings allowed
cargo run -- --name Ada                           # prints "Hello, Ada!"
```

Tests (cargo-nextest runs each test in its own process):

```bash
cargo nextest run --locked                        # fast tests; the slow test is skipped
cargo nextest run --locked --run-ignored only     # slow tests only
cargo test --doc --locked                         # doctests (nextest does not run them)
cargo llvm-cov nextest --profile ci --run-ignored all --locked --fail-under-lines 80
```

Quality and security checks, the same as CI:

```bash
cargo fmt --all --check
cargo clippy --all-targets --all-features --locked -- -D warnings
cargo deny check advisories bans sources          # vulnerable, unmaintained, or yanked crates
cargo shear                                       # unused dependencies
typos                                             # spelling
zizmor --offline .github/workflows                # workflow security
prek run --all-files                              # every hook, on every file
```

Mark slow tests with `#[ignore = "slow: ..."]`. Tests must be deterministic: inject
outputs (for example a `Vec<u8>` as the `impl Write`) rather than using the network,
the clock, or shared state.

#### Tool versions

Every version is pinned. When you change one, change every place listed for it in the
same pull request.

| Tool | Version | Pinned in | Updated by |
|------|---------|-----------|------------|
| Rust toolchain | 1.100.1 | `rust-toolchain.toml`; `rust-version` in `Cargo.toml` | Dependabot (`rust-toolchain.toml`); `rust-version` manual |
| Crates (clap, thiserror, anyhow, tracing, tracing-subscriber) | see `Cargo.toml` | `Cargo.toml`, `Cargo.lock` | Dependabot |
| GitHub Actions | see workflows | `.github/workflows/*.yaml` (commit SHA + version comment) | Dependabot |
| Dev container features (uv, Terraform, GitHub CLI) | see file | `.devcontainer/devcontainer.json`, `devcontainer-lock.json` | Dependabot (feature); tool `version` options manual |
| Terraform | 1.17.2 | `smoke_test.yaml` (`terraform_validate`), `devcontainer.json` | manual |
| GitHub CLI | 2.107.0 | `devcontainer.json` | manual |
| cargo-binstall | 1.30.0 | `postCreateCommand.sh` | manual |
| prek | 0.6.1 | `postCreateCommand.sh` | manual |
| cargo-nextest | 0.9.154 | `smoke_test.yaml` `env`, `postCreateCommand.sh` | manual |
| cargo-llvm-cov | 0.9.4 | `smoke_test.yaml` `env`, `postCreateCommand.sh` | manual |
| cargo-deny | 0.22.3 | `smoke_test.yaml` `env`, `postCreateCommand.sh` | manual |
| cargo-shear | 1.14.1 | `smoke_test.yaml` `env`, `postCreateCommand.sh` | manual |
| typos | 1.53.0 | `smoke_test.yaml` `env`, `postCreateCommand.sh` | manual |
| zizmor | 1.33.1 | `smoke_test.yaml` `env`, `postCreateCommand.sh` | manual |
| gitleaks | 8.30.1 | `smoke_test.yaml` `env`, `postCreateCommand.sh` | manual |
| cargo-semver-checks | 0.52.0 | `smoke_test.yaml` `env`, `postCreateCommand.sh` | manual |
| release-plz | 0.5.0 | `release-plz.yml` (`version` input), `postCreateCommand.sh` | manual |
| cargo-dist | 0.34.0 | `dist-workspace.toml` (`cargo-dist-version`), `postCreateCommand.sh`; regenerate `release.yml` with `dist generate` | manual |

The prek hooks in `.pre-commit-config.yaml` call these installed binaries, so they have
no `rev`s of their own and always match CI.

<!-- omit in toc -->
##### Manual version bumps

For the rows marked "manual":

- [ ] Check for new releases at least monthly.
- [ ] Change every place listed in the table in one pull request.
- [ ] Run `prek run --all-files` locally and let the full CI run.
- [ ] Use a `chore(deps):` pull request title.

#### Creating a Pull Request
<!-- TODO -->


### Improving The Documentation
<!-- TODO
Updating, improving and correcting the documentation

-->

## Style guides
### Commit Messages

We use [Conventional Commits](https://www.conventionalcommits.org/). release-plz reads
them to pick the next version and to write `CHANGELOG.md`.

```text
<type>[optional scope][!]: <description>

[optional body]

[optional footer(s)]
```

Types:

- `feat`: a new feature (minor version bump);
- `fix`: a bug fix (patch version bump);
- `docs`: documentation only;
- `chore`: maintenance, such as dependency bumps (`chore(deps): ...`);
- `refactor`: a code change that neither fixes a bug nor adds a feature;
- `test`: adding or changing tests;
- `ci`: CI and release workflows.

A breaking change is marked with `!` after the type (`feat!: remove --name`) or with a
`BREAKING CHANGE:` footer. It gets a major bump (a minor bump before 1.0).

Pull requests are squash-merged, so **the PR title becomes the commit message**: give
every PR a Conventional Commit title.

## Release Setup

Releases are automated:

1. Every push to `main` runs `.github/workflows/release-plz.yml`. It opens or updates a
   single **release PR** that bumps the version in `Cargo.toml` and adds a section to
   `CHANGELOG.md`, based on the Conventional Commits since the last release.
2. CI runs on the release PR like on any other PR. There, the API compatibility check
   (cargo-semver-checks) is blocking: the version bump must match the API changes.
3. When you merge the release PR, release-plz pushes the tag `v<version>`.
4. The tag starts `.github/workflows/release.yml` (generated by cargo-dist). It builds the
   binaries for Linux, macOS, and Windows and, only if every build succeeds, creates
   the GitHub Release with the archives, checksums, shell and PowerShell installers,
   and the release notes.

Releases are published **only as GitHub Releases**. Publishing to crates.io is
deliberately turned off (`publish = false` in `Cargo.toml` and `release-plz.toml`). To
turn it on later: set `publish = true` in both files (and remove `git_only` from
`release-plz.toml`), and add a `CARGO_REGISTRY_TOKEN` Actions secret.

#### Create the release GitHub App

The release workflow needs a token from a GitHub App. Pushes, tags, and PRs made with
the default `GITHUB_TOKEN` do not start other workflows, so without the App, CI would
not run on the release PR and the tag would not start the binary release.

1. [Create a GitHub App](https://docs.github.com/en/apps/creating-github-apps/registering-a-github-app/registering-a-github-app)
   on your account or organization. It needs no webhook. Repository permissions:
   - Contents: Read and write;
   - Pull requests: Read and write.
2. Generate a private key for the App, and install the App on this repository only.
3. Add two Actions secrets to the repository (Settings → Secrets and variables →
   Actions):
   - `RELEASE_APP_ID`: the App ID;
   - `RELEASE_APP_PRIVATE_KEY`: the full contents of the private key file.

If the secrets are missing, the release workflow fails with a message that links here.

**Simpler fallback:** a [fine-grained personal access token](https://github.com/settings/personal-access-tokens/new)
limited to this repository, with Contents and Pull requests set to Read and write. Use it
in place of the App token in `release-plz.yml` (pass it as `GITHUB_TOKEN` and to
`actions/checkout`). It is tied to a person's account and expires, so the App is
preferred.

## Join The Project Team
<!-- TODO -->

<!-- omit in toc -->
## Attribution
This guide is based on the [contributing.md](https://contributing.md/generator)!
