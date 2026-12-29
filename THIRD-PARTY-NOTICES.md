# Third-party notices

ArchSage as a whole is licensed under [Apache-2.0](./LICENSE). The parts below
carry their own terms, which continue to apply to them.

## rust-code-analysis (MPL-2.0)

The metric engine is a port of
[rust-code-analysis](https://github.com/mozilla/rust-code-analysis) by Mozilla and
its contributors, licensed under the [Mozilla Public License 2.0](./LICENSES/MPL-2.0.txt).
These files contain code or tables derived from it and are available under that
license; changes to them must stay available under it too:

- `crates/archsage-plugins/src/engine/cognitive.rs`
- `crates/archsage-plugins/src/engine/core.rs`
- `crates/archsage-plugins/src/engine/halstead.rs`
- `crates/archsage-plugins/src/engine/loc.rs`
- `crates/archsage-plugins/src/engine/mod.rs`
- `crates/archsage-plugins/src/engine/roles.rs`
- `crates/archsage-plugins/src/engine/structural.rs`
- `crates/archsage-plugins/src/languages/rust/dialect.rs`
- `crates/archsage-plugins/src/languages/rust/config.toml`
- `crates/archsage-plugins/src/languages/python/dialect.rs`
- `crates/archsage-plugins/src/languages/python/config.toml`
- `crates/archsage-plugins/src/languages/ecmascript/dialect.rs`
- `crates/archsage-plugins/src/languages/ecmascript/config.toml`

Their source is this repository: <https://github.com/henry-branco/archsage>.

## Embedded in the HTML report

`crates/archsage-viewer/src/assets/graphviz.umd.js` is the unmodified
`dist/graphviz.umd.js` of [@hpcc-js/wasm](https://github.com/hpcc-systems/hpcc-js-wasm)
2.33.7, by HPCC Systems, under [Apache-2.0](./LICENSE). It contains:

| Component | License | Source |
|---|---|---|
| Graphviz 14.1.5 | [EPL-2.0](./LICENSES/EPL-2.0.txt) | <https://gitlab.com/graphviz/graphviz/-/tree/14.1.5> |
| Expat | [MIT](./LICENSES/MIT-expat.txt) | <https://github.com/libexpat/libexpat> |
| fzstd | [MIT](./LICENSES/MIT-fzstd.txt) | <https://github.com/101arrowz/fzstd> |

`crates/archsage-viewer/src/assets/snarkdown.umd.js` is the unmodified build of
[snarkdown](https://github.com/developit/snarkdown) 2.0.0, by Jason Miller, under
[MIT](./LICENSES/MIT-snarkdown.txt).

## Rust dependencies

The compiled binary also links the crates listed in `Cargo.lock`, each under the
license stated in its own package.
