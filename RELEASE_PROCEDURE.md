# How to release new crate versions

The crates are published to crates.io as `teloxide-fork-core`, `teloxide-fork-macros` and `teloxide-fork` (the library names stay `teloxide_core`, `teloxide_macros` and `teloxide`). Releases are made by the **Release** GitHub Actions workflow, which runs `cargo release`.

## Release

1. If it's a breaking release, add the new version to `MIGRATION_GUIDE.md` and merge that into `master` first.
2. Make sure the `## unreleased` sections of the changelogs of the released crates are up to date. Wait for the **CI succeeded** check to pass on the exact commit at the tip of `master`; an earlier green commit does not qualify.
3. Open *Actions → Release → Run workflow* on the `master` branch and choose:
   - `package`: exactly one of `teloxide-fork-core`, `teloxide-fork-macros`, or `teloxide-fork`;
   - `level`: `patch`, `minor` or `major`.
4. The workflow bumps versions (including the version requirements between the crates), updates READMEs and changelogs, commits, tags (`core-vX.Y.Z`, `macros-vX.Y.Z`, `vX.Y.Z`), publishes to crates.io, pushes, and creates GitHub Releases with the changelog sections as notes.

## Notes

- When releasing several crates, publish the dependencies first: `teloxide-fork-core` → `teloxide-fork-macros` → `teloxide-fork`. Make any necessary changes to the dependent crate's version requirements in `master`. Wait for fresh CI on `master` between runs. A push from the Release workflow's built-in GitHub token does not start other workflows; if CI isn't running for the new `master` HEAD, dispatch **Continuous integration** on `master` manually.
- The `CARGO_REGISTRY_TOKEN` repository secret must contain a crates.io token with publish rights for all three crates.
- GitHub Releases are only created if missing and only for a tag that already exists on GitHub.

## Recovering from a partial failure

1. Check the workflow logs, crates.io, and the remote commit and tag. Do **not** rerun the version bump until you know which steps completed.
2. If neither the intended version nor its tag exists and the bump was not pushed, fix the failure and dispatch again on a green `master`.
3. If the version is already on crates.io but its release commit/tag were not pushed, reconstruct the same release commit from the workflow's starting SHA and logs. Review the packaged source on crates.io against it, then push the missing commit and tag without rewriting `master`. If the commit/tag were pushed but the version is absent on crates.io, publish the existing version from the reviewed tag after checking CI; do not bump again.
4. If only the GitHub Release is missing, use the published tag and corresponding changelog section: `gh release create "$tag" --verify-tag --title "$tag" --notes-file notes.md`. Skip this if `gh release view "$tag"` succeeds.
5. Wait for CI on the current `master` before dispatching the next package.
