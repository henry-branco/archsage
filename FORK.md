# About this fork

ArchSage is based on [code-ranker](https://github.com/code-ranker-com/code-ranker)
5.0.4 (commit `348bb2b`), created by Roman Fedorov and licensed under Apache-2.0.
The original [LICENSE](./LICENSE), copyright, NOTICE text and
[TRADEMARK.md](./TRADEMARK.md) are kept.

## Changes from code-ranker 5.0.4

- **Renamed** the command, crates, configuration and output, as the original
  trademark policy requires of a modified version.
- **Release and hosted-service workflows are off.** See
  [.github/release-workflows](./.github/release-workflows/README.md).
- **Third-party credits.** The parts derived from rust-code-analysis (MPL-2.0) and
  the libraries embedded in the HTML report are now identified and licensed as such.
- **Version restarts at 0.1.0.** The config and snapshot formats keep version 5.0.
- **No CLA.** Contributions are accepted under Apache-2.0 itself.
- **Security:** snapshot-derived text is escaped in the HTML report (upstream's
  own pending fix), and vulnerable dependencies are updated.
- **Python imports:** `src/` layouts, monorepos and relative imports in
  `__init__.py` now resolve to files instead of being lost or shown as external
  packages.

## Migrating from code-ranker

| code-ranker | ArchSage |
|---|---|
| `code-ranker` command | `archsage` |
| `code-ranker.toml` | `archsage.toml` |
| `[workspace.metadata.code-ranker]` in `Cargo.toml` | `[workspace.metadata.archsage]` |
| `.code-ranker/` output directory | `.archsage/` |
| `codeRankerRuleLocation/v1` SARIF fingerprint | `archsageRuleLocation/v1` |

The old names are not read. The options inside the configuration file are the same.
