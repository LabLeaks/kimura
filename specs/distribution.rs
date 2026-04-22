/**
@group DISTRIBUTION.PACKAGE
Package identity for installed and published `kimura` artifacts.

@spec DISTRIBUTION.PACKAGE.CARGO_PACKAGE_NAME
Kimura publishes the package as `kimura`.

@spec DISTRIBUTION.PACKAGE.BINARY_NAME
Kimura installs the `kimura` binary from the `kimura` package.

@group DISTRIBUTION.GITHUB_RELEASES
GitHub Releases distribution contract.

@spec DISTRIBUTION.GITHUB_RELEASES.REPOSITORY_URL
Kimura release automation declares the `https://github.com/LabLeaks/kimura` repository URL.

@spec DISTRIBUTION.GITHUB_RELEASES.WORKFLOW
Kimura keeps a GitHub Actions release workflow in `.github/workflows/release.yml`.

@spec DISTRIBUTION.GITHUB_RELEASES.ARCHIVES
Kimura release planning produces versioned archives for the supported target platforms.

@spec DISTRIBUTION.GITHUB_RELEASES.CHECKSUMS
Kimura release planning produces checksums for its release archives.

@group DISTRIBUTION.HOMEBREW
Homebrew distribution automation contract.

@spec DISTRIBUTION.HOMEBREW.TAP_REPOSITORY
Kimura Homebrew automation targets `LabLeaks/homebrew-tap` and the `Formula/kimura.rb` formula path.

@spec DISTRIBUTION.HOMEBREW.REQUIRED_ARCHIVES
Kimura Homebrew automation requires the macOS and Linux release archives declared in `scripts/release-assets.json`.

@group DISTRIBUTION.RELEASE_FLOW
Local release publication flow.

@spec DISTRIBUTION.RELEASE_FLOW.CHECKLIST
Before publishing, the release script interactively confirms easy-to-forget release tasks such as updating `README.md` and release notes.

@spec DISTRIBUTION.RELEASE_FLOW.CONFIRMS_MANUAL_RELEASE_REVIEW
Before publishing, the release script interactively confirms that the local Rust release review was run and its findings were triaged.

@spec DISTRIBUTION.RELEASE_FLOW.SKIP_CHECKLIST_BYPASSES_CHECKLIST
The release script accepts `--skip-checklist` to bypass the interactive prerelease checklist.

@spec DISTRIBUTION.RELEASE_FLOW.DRY_RUN
The release script dry-run prints the planned checklist and publication commands without creating a tag, moving `main`, pushing to origin, or updating Homebrew.

@spec DISTRIBUTION.RELEASE_FLOW.REHEARSAL
Local release rehearsal reports the target version, publish destinations, required local tools, and planned publication commands without mutating refs or publishing artifacts.

@spec DISTRIBUTION.RELEASE_FLOW.MATCHES_MANIFEST_VERSION
The release script requires the requested tag version to exactly match the current package version.

@spec DISTRIBUTION.RELEASE_FLOW.PUSHES_MAIN_AND_TAG
The release script publishes the release revision by pushing the `main` bookmark with Jujutsu and the release Git tag to origin.

@spec DISTRIBUTION.RELEASE_FLOW.ALLOW_EXISTING_TAG_FORCE_PUSHES_TAG
When retrying a release with `--allow-existing-tag`, the release script force-pushes the existing Git tag to the selected release revision.

@spec DISTRIBUTION.RELEASE_FLOW.VERIFIES_GITHUB_RELEASE
After pushing the release tag, the release script waits for GitHub release artifacts to publish and verifies the release asset set.

@spec DISTRIBUTION.RELEASE_FLOW.UPDATES_HOMEBREW
After the GitHub release is published, the release script updates the Homebrew tap formula for the current version and verifies the published formula against the release assets.
*/
