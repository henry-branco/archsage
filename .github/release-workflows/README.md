# Release workflows that are off

GitHub only runs workflows in `.github/workflows/`, so nothing here runs. crates.io
and PyPI have their own manual workflows there. What remains came from code-ranker:

- `release.yml` builds binaries for a GitHub Release and publishes to npm.
- `docker.yml` publishes to Docker Hub and GHCR, from that release's binaries.
- `publish.yml` and `verify.yml` dispatch and check all of them together.

Before moving one back, own the package name and prefer Trusted Publishing (OIDC)
to the long-lived tokens these files expect.
