# Changelog

## Unreleased

### Added

- ArchSage has a logo, shown in the README and in the HTML report (header and
  browser tab). The files are in [`assets/logo/`](./assets/logo/).

## 0.1.1

### Fixed

- **Python:** a standard library import such as `import json` could link to a project
  package of the same name, creating a dependency that does not exist
  ([#9](https://github.com/henry-branco/archsage/issues/9)). This came with the import
  changes in 0.1.0. The figure of 526 internal dependencies found in Poetry, quoted
  for that release, included 11 of them; the correct number is 515.
- **JavaScript and TypeScript:** `./user.service` could link to `user.ts`, and
  `./data.json` to `data.ts`. `.` and `..` were shown as external packages
  ([#8](https://github.com/henry-branco/archsage/pull/8)).

Reports can show fewer dependencies and cycles than 0.1.0 for these reasons.

## 0.1.0

First release, forked from code-ranker 5.0.4. See [FORK.md](./FORK.md).
