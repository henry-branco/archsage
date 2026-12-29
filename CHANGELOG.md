# Changelog

## Unreleased

### Added

- ArchSage has a logo, shown in the README and in the HTML report (header and
  browser tab). The files are in [`assets/logo/`](./assets/logo/).

### Changed

- **Python:** imports under `if TYPE_CHECKING:` are type-only dependencies. They count
  as coupling, but no longer as cycles, since they do not run
  ([#13](https://github.com/henry-branco/archsage/issues/13)). Projects that use them
  can show far fewer cycles: Home Assistant goes from 195 groups to 14.
- `report` goes on when one language of several fails, and names it. `check` still
  fails ([#16](https://github.com/henry-branco/archsage/issues/16)).

### Fixed

- **Python:** projects without `pyproject.toml`, `setup.py` or `setup.cfg` gave an empty
  report. `requirements.txt`, `Pipfile`, `uv.lock`, `poetry.lock` and `manage.py` are
  recognized, and so is a folder with only `.py` files
  ([#10](https://github.com/henry-branco/archsage/issues/10)).
- Virtual environments are skipped whatever their name, in every language that scans
  folders ([#11](https://github.com/henry-branco/archsage/issues/11)).
- **Python:** a script importing a file next to it was shown as depending on an external
  package ([#12](https://github.com/henry-branco/archsage/issues/12)).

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
