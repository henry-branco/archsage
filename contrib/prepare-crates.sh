#!/usr/bin/env bash
# Copy the root README, license files and doc corpus into each crate, so the
# published packages are complete. Run this before
# `cargo publish --workspace --allow-dirty`, and `git clean -fd crates` after.
# The copies are deliberately not git-ignored: cargo would leave them out.
set -euo pipefail
cd "$(dirname "$0")/.."
for d in crates/*/; do
  rm -rf "$d/LICENSES"
  cp README.md LICENSE NOTICE THIRD-PARTY-NOTICES.md "$d"
  cp -R LICENSES "$d/LICENSES"
done
rm -rf crates/archsage-cli/plugins
cp -R plugins crates/archsage-cli/plugins
