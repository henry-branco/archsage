# Installation

ArchSage is not published to any package registry yet. Do not install a package
named `archsage` from crates.io, npm or PyPI: it would not come from this project.

With a [Rust toolchain](https://rustup.rs) (1.88 or newer):

```sh
cargo install --git https://github.com/henry-branco/archsage archsage
```

Or from a checkout:

```sh
git clone https://github.com/henry-branco/archsage
cd archsage
cargo install --path crates/archsage-cli
```

The result is a single executable with no runtime dependencies.

## Verify

```sh
archsage --version
```

Then point it at a project — see the [CLI reference](archsage-cli/CLI.md) and the
copy-paste [use cases](archsage-cli/USE-CASES.md).
