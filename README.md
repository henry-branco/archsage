# ArchSage

<p align="center">
  <img src="https://raw.githubusercontent.com/henry-branco/archsage/main/assets/logo/archsage-banner.png" alt="ArchSage: a robot wizard turning a tangled dependency graph into a layered architecture" width="720">
</p>

**AI-ready architecture analysis for your codebase.**

[![CI](https://github.com/henry-branco/archsage/actions/workflows/ci.yml/badge.svg)](https://github.com/henry-branco/archsage/actions/workflows/ci.yml)
[![License](https://img.shields.io/badge/license-Apache--2.0-blue.svg)](https://github.com/henry-branco/archsage/blob/main/LICENSE)

> ArchSage is an independent fork of
> [code-ranker](https://github.com/code-ranker-com/code-ranker) by Roman Fedorov,
> based on version 5.0.4. It is not affiliated with or endorsed by the original
> project. See [FORK.md](https://github.com/henry-branco/archsage/blob/main/FORK.md) for what changed.

Structural-analysis tool for **Rust** (production-ready) plus **Python, TypeScript/JavaScript, Go, C, C++, C# and Markdown** (beta) codebases. Built **AI-agent-friendly first** — finds where a project has structural problems and hands an actionable shortlist to a human or an AI agent for the actual refactor.

**👉 Map your codebase's worst structural problems in 30 seconds — [jump to the Rust quick start](#rust-quick-start) and run it on your repo now.**

**Status:** 0.1.1 — the Rust analyzer is production-ready; the other languages are beta, so their output shapes may still change.

## Rust quick start

```sh
cargo install archsage  # or: pip install archsage
archsage report .       # make html report in .archsage/ folder
```

`report .` needs no flags: it writes a self-contained HTML report (plus a JSON
snapshot) into `.archsage/`. Open the latest `…-<commit>.html` to explore the
dependency graph, per-file metrics, and the AI prompt generator. Everything
below is detail.

## Offline & private

archsage always runs **entirely on your machine**. It makes **no network calls**, sends **no telemetry or analytics**, and **never uploads your code or analysis results** anywhere. Generated HTML reports are self-contained — no CDN, no external requests, no tracking.

## AI agents friendly

**Hand your codebase to an AI agent and let it fix the worst spot.** archsage is built to feed work straight to an AI coding agent (Claude Code, Cursor, …). Run **`archsage docs <lang> ai`** in your repo (e.g. `archsage docs rust ai`) — it prints a short, offline playbook (no network) that teaches the agent which two metrics matter (dependency cycles `ADP`, coupling `HK`) and the exact fix loop (scorecard → snapshot → fix → re-check → before/after report), for your project's language.

Then just ask, e.g.:

- *"Run `archsage docs rust ai` and follow it: find the worst dependency cycle in this project and propose a refactor that breaks it — show me the plan before changing code."*
- *"Run `archsage docs rust ai` for the playbook, then find the most complex / highest-HK file and analyze how to split it; explain what the split buys for me (lower coupling, smaller blast radius). Take a **before report**, apply the split, take an **after report**, and show me the **HTML diff**."*

The agent drives the CLI itself — `archsage docs <lang> ai` spells out the commands and the loop, so no glue is needed. (Prefer a file in context? The same playbook lives at [docs/ai-skill.md](https://github.com/henry-branco/archsage/blob/main/docs/ai-skill.md).)

## What it finds

- **Files that grew too complex and should be split.** Per-file cyclomatic / cognitive / Halstead / MI metrics; flags files above your threshold.
- **Strong coupling between files.** Computes fan-in / fan-out / HK on the file dependency graph; surfaces the files that everything depends on (or that depend on everything). Third-party libraries are tracked separately as depth-1 external nodes (`fan_out_external`), so they never inflate your internal-coupling numbers.
- **Cyclic dependencies.** Detects SCCs in the file graph — including the silent ones the compiler does not catch.
- **Files that are just too big.** Raw LOC, public surface size per file.

The tool **does not refactor for you**. It produces a structured, machine-readable list of problem spots and an offline HTML report a human or an LLM can act on.

## CI integration

Runs as a linter. Configure thresholds in `archsage.toml`; the CLI exits non-zero when the codebase breaches them — so a PR that introduces a new cycle, a file above your cognitive budget, or a file above your LOC limit fails the build.

```sh
archsage check . \
  --threshold file.cognitive=25 --threshold file.loc=800
```

The linter is the `check` command — exits non-zero on any cycle or threshold violation, e.g. a PR that introduces a new file-level cycle or a file above your LOC limit (`mutual` and `chain` cycle checks are on by default). See [docs/CLI.md](https://github.com/henry-branco/archsage/blob/main/docs/archsage-cli/CLI.md) for all flags.

**Add it to your pipeline today** — one `archsage check` step stops new cycles and bloat from ever landing.

## Full CLI

Written in Rust — fast, memory-safe, single static-ish binary with **no runtime dependencies** (no Python, no Node, no JVM, no shared libs to install). One file on PATH, done.

Two commands: `check` (linter — exits non-zero on violations; with `--baseline`, a relative regression gate) and `report` (snapshot JSON + offline HTML; with `--baseline`, a baseline↔current diff). Both accept a directory **or** an existing `.json`/`.html` snapshot as input — analyze once, then run cheap passes over the snapshot. No daemon, no language server, no plugin host required at runtime. Full reference: [docs/CLI.md](https://github.com/henry-branco/archsage/blob/main/docs/archsage-cli/CLI.md).

## HTML report with dynamic diagrams

`archsage report` writes a single self-contained HTML file with:

- An interactive file dependency graph; third-party libraries appear as depth-1 external nodes in a distinct amber colour with dashed edges.
- Graphviz-laid-out graph with pan/zoom and live filtering.
- Sortable table per metric; click a node to open its neighbourhood.
- "Prompt generator" panel that copies a ready-to-paste prompt (one for each principle: ADP, SRP, OCP, LSP, ISP, DIP, DRY, KISS, LoD, MISU, CoI, YAGNI; plus *Reduce Complexity*, *Split Components*) — feed the prompt + the selected nodes to your AI agent.

No network, no analytics, no telemetry. Open in any browser, share as a file.

## Install

```sh
cargo install archsage   # builds with a Rust toolchain, 1.88 or newer
pip install archsage     # prebuilt for Linux and Windows x64; needs Rust elsewhere
```

More in [docs/installation.md](https://github.com/henry-branco/archsage/blob/main/docs/installation.md).

## Quick start

```sh
# lint a project — non-zero exit on violations (CI linter)
archsage check ./path/to/project

# analyze and write a snapshot JSON + offline HTML report
archsage report
# → .archsage/{ts}-{git-hash-3}.json + .archsage/{ts}-{git-hash-3}.html
#   (override paths via --output.<fmt>.path or [output.<fmt>] in archsage.toml)

# before / after refactor comparison: an HTML diff against a baseline snapshot
archsage report . --baseline .archsage/before.json
```

Built-in plugins for all nine supported languages (`rust` uses cargo + syn; Rust is production-ready, the rest are beta) — all compiled into the single binary, nothing to install.

## Documentation

- [Installation](https://github.com/henry-branco/archsage/blob/main/docs/installation.md) — every install channel with exact commands
- [CLI](https://github.com/henry-branco/archsage/blob/main/docs/archsage-cli/CLI.md) — commands, flags, and examples
- [Rule reference](https://github.com/henry-branco/archsage/blob/main/docs/archsage-cli/ERRORS.md) — rule ids grouped by concern (`CYC`/`CPX`/`CPL`/`SIZ`), per-file thresholds (`file`), what each flags, and how to fix it
- [Config](https://github.com/henry-branco/archsage/blob/main/docs/archsage-cli/config.md) — `archsage.toml` schema
- [AI agent skill](https://github.com/henry-branco/archsage/blob/main/docs/ai-skill.md) — a short playbook to attach to an AI agent's context (the ADP/HK fix loop)
- [PRD](https://github.com/henry-branco/archsage/blob/main/docs/PRD.md) — product requirements
- [DESIGN](https://github.com/henry-branco/archsage/blob/main/docs/DESIGN.md) — technical design
- [Why structure matters](https://github.com/henry-branco/archsage/blob/main/docs/why-structure-matters.md) — the empirical evidence (studies, books, statistics) behind the signals archsage measures
- [Principles corpus](https://github.com/henry-branco/archsage/blob/main/plugins/) — Rust / Python / TypeScript principle catalogues used by the prompt generator

## Try it now

```sh
cargo install archsage && archsage report . && open .archsage/
```

One command on any Rust project — you'll have an interactive structural map and an AI-ready shortlist in seconds. ⭐ the repo if it helps.

## License

[Apache-2.0](https://github.com/henry-branco/archsage/blob/main/LICENSE). Original work copyright (c) 2026 Roman Fedorov; see
[NOTICE](https://github.com/henry-branco/archsage/blob/main/NOTICE). Parts derive from or embed work under MPL-2.0, EPL-2.0 and MIT;
[THIRD-PARTY-NOTICES.md](https://github.com/henry-branco/archsage/blob/main/THIRD-PARTY-NOTICES.md) lists them. "code-ranker" is a trademark of Roman Fedorov, used here only
to name the project ArchSage derives from ([TRADEMARK.md](https://github.com/henry-branco/archsage/blob/main/TRADEMARK.md) is the
original project's policy).
