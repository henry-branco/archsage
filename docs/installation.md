# Installation

```sh
# Rust — builds from source with a toolchain, 1.88 or newer
cargo install archsage

# Python (pip / uv / pipx) — the same binary
pip install archsage
```

PyPI has prebuilt binaries for Linux (x86_64, aarch64) and Windows (x86_64).
Elsewhere, including macOS, pip builds from source unless a binary for your system
is listed on PyPI, and that needs a Rust toolchain.

ArchSage is not on npm or Docker Hub.

From a checkout:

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
