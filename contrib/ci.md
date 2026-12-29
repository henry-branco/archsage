# CI

How continuous integration runs for `archsage`.

## Workflow

`.github/workflows/ci.yml` runs on every push to `main` and on every pull
request. Its jobs run in parallel:

| Job | Steps | Gate |
|---|---|---|
| **Test & lint** | `cargo fmt --all --check` → `cargo clippy --workspace --all-targets -- -D warnings` → `cargo machete` → `cargo test --workspace` | Fails the build on any formatting drift, clippy warning, unused dependency, or failing test. |
| **Security audit** | `cargo audit` against the [RustSec](https://rustsec.org) advisory DB | Fails the build on a known vulnerability in any locked dependency. Informational advisories (unmaintained / unsound) are reported but do **not** fail — only actual vulnerabilities gate. |

Toolchain is `stable` (`dtolnay/rust-toolchain`); builds are cached with
`Swatinem/rust-cache`.

## Reproduce locally

The `test` job mirrors the `Makefile`:

```sh
make all        # build + test + lint (lint = fmt-check + clippy + machete + lint-md)
# or individually:
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo machete    # unused-dependency check; `make machete-fix` to auto-remove
cargo test --workspace
```

`make lint` (hence `make all`) also runs [`cargo machete`](https://github.com/bnjbvr/cargo-machete)
to fail on any unused crate dependency (the CI `Test & lint` job runs it too).
It is detect-only — `make all` never rewrites `Cargo.toml`; run `make
machete-fix` to drop the dep, or whitelist a genuine false positive under
`[package.metadata.cargo-machete]`.

Coverage, the same way CI generates it:

```sh
cargo llvm-cov --workspace --lcov --output-path lcov.info
cargo llvm-cov --workspace --summary-only                   # quick % in the terminal
```

Security audit (`cargo install cargo-audit` first):

```sh
cargo audit
```

## Other workflows

`codeql.yml` runs code scanning on pushes to `main`, pull requests and weekly.
`pages.yml` publishes the report to GitHub Pages and is manual. `crates-io.yml`
and `pypi.yml` publish a release, only when started by hand from `main`. The other
release workflows are off: see `.github/release-workflows/README.md`.
