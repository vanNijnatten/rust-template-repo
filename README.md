# Rust Template Repo

![Smoke Test](https://github.com/vanNijnatten/rust-template-repo-v2/actions/workflows/smoke_test.yaml/badge.svg)
[![security: cargo-deny](https://img.shields.io/badge/security-cargo--deny-blue.svg)](https://github.com/EmbarkStudios/cargo-deny)

The Rust Template Repo is a project on...

- **Website:** https://projects.vannijnatten.dev/rtp
- **Documentation:** https://docs.vannijnatten.dev/rtp


# Install

Install the latest release of the starter binary (Linux and macOS):

```bash
curl --proto '=https' --tlsv1.2 -LsSf https://github.com/vanNijnatten/rust-template-repo-v2/releases/latest/download/rust-template-repo-installer.sh | sh
```

On Windows (PowerShell):

```powershell
powershell -ExecutionPolicy Bypass -c "irm https://github.com/vanNijnatten/rust-template-repo-v2/releases/latest/download/rust-template-repo-installer.ps1 | iex"
```

Archives and checksums for every platform are on the
[Releases](https://github.com/vanNijnatten/rust-template-repo-v2/releases) page.


# First Steps When Using the Template Repo
- `specify init --integration claude .`
- Open Claude Code
- `/specify "[Some description of what you want to build]"`
- `/plan "[something]"`
- `/tasks "[something]"`
- `/implement "[something]"`
- Try the starter program: `cargo run -- --name you`


# Code of Conduct

The Rust Template Repo is an open source project developed by a lonely developer in need of contributors.
- Please read the [Code of Conduct](./docs/CODE_OF_CONDUCT.md) for guidance on how to interact with others in a way that makes a community thrive.
- Please also read how to [Contribute](./docs/CONTRIBUTING.md), if you would like to contribute.


# Call for Contributions

Writing code isn’t the only way to contribute. You can also:
- review pull requests
- help us stay on top of new and old issues
- develop tutorials, presentations, and other educational materials
- develop graphic design for our brand assets and promotional materials
- translate website content
- help with outreach and onboard new contributors
- write grant proposals and help with other fundraising efforts

If you are new to contributing to open source, [this guide](https://opensource.guide/how-to-contribute/) helps explain why, what, and how to successfully get involved.
