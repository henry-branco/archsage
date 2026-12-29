# Release workflows (off)

GitHub only runs workflows in `.github/workflows/`, so nothing here runs. These
came from code-ranker and publish to crates.io, PyPI, npm, Docker Hub and GHCR.

Before moving one back:

1. Own the package name on that registry.
2. Prefer Trusted Publishing (OIDC) to the long-lived tokens these files expect.
3. Move `verify.yml` too: `publish.yml` checks that it passed.
