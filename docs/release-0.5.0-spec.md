# Release preparation spec: 0.5.0

## Objective

Prepare the merged sororewind changes since `0.4.2` for a `0.5.0` release
(PR #69). It adds `--envelope`, for calls refused in simulation, and guidance
for two Stellar Asset Contract balance errors. Public enums gain variants,
which breaks exhaustive matches in code that uses the library, so for this
pre-1.0 crate the next version is `0.5.0` and not a patch.

## Scope

- Set the package version in `Cargo.toml` and the root package entry in
  `Cargo.lock` to `0.5.0`.
- Move the accumulated `Unreleased` changes to a dated `0.5.0` changelog
  section and leave an empty `Unreleased` heading for later work.
- Set the Action's version in the README example to `v0.5.0`.
- Keep the existing GitHub release workflow as the binary release mechanism;
  it creates a GitHub Release from a version tag after required checks pass.

## Compatibility notes

- `RewindError`, `Step` and `diagnostic::EvidenceSource` have new variants.
- `diagnostic.details.hostMessage` is now also present for Stellar Asset
  Contract errors, and the summary of a contract error's finding includes its
  name. No field was removed, renamed or given another meaning, so
  `schemaVersion` stays `1`.
- `--envelope` prints another JSON document, with
  `status: "simulation_failed"` and `replay.status: "not_compared"`. Its exit
  code is `0` when the refusal was explained and `1` otherwise.
- The compact text output has a `message` line for Stellar Asset Contract
  errors. Exit codes of a replay are unchanged.

## Acceptance criteria

- Manifest, lockfile, changelog and README example identify version `0.5.0`
  consistently.
- `cargo package --locked` succeeds, verifying package contents and build.
- CI passes for the release preparation commit on the default branch before
  the release tag is created.
- The version tag is created only after explicit approval of the prepared
  release. The release workflow does not publish the crate to crates.io, so
  `cargo publish --locked` is run by hand from the tagged commit after the
  GitHub Release succeeds.
- After the GitHub Release, the `replay-action` job in
  `.github/workflows/ci.yml` moves to `v0.5.0`. Until then it stays on
  `v0.4.2`, because it downloads a published release.

## Current execution

- PR #69 was merged without the macOS tests: GitHub had no macOS runner
  available, twice. They must pass before the release tag is created.
- The release tag has not been created.
