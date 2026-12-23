# Releasing MacTreeSize

The [CI and release workflow](../.github/workflows/ci.yml) takes the version from `Cargo.toml`. Only a pushed tag matching that version exactly, such as `v1.0.0`, can publish a release. Versions use three numeric components.

| Event | Checks | Downloadable build | GitHub Release |
| --- | --- | --- | --- |
| Pull request | Formatting, Clippy, tests | — | — |
| Push to `main` | Same checks | Universal ZIP and SHA-256 checksum | — |
| Manual run, including on a tag | Same checks | Universal ZIP and SHA-256 checksum | — |
| Push a matching version tag | Same checks | Universal ZIP and SHA-256 checksum | Published with generated notes |

## Rehearse a release

Open **Actions → CI and release → Run workflow**, select the branch, and run it. Download the **MacTreeSize-macOS-universal** artifact from the completed run. Extract the outer Actions archive to find the app ZIP and `SHA256SUMS`. Artifacts are retained for 14 days.

To reproduce the package locally with the [build prerequisites](../README.md#build-from-source), run these commands from the repository root.

```sh
rustup target add aarch64-apple-darwin x86_64-apple-darwin
./scripts/bundle-macos.sh --universal
./scripts/package-release.sh
(cd dist/release && shasum -a 256 -c SHA256SUMS)
```

Packaging extracts the ZIP into a temporary directory and verifies the version, executable, icon, both architectures, and code signature. Open the extracted app and scan a sample folder before tagging. The automated tests run on Apple Silicon. Test on an Intel Mac when available.

## Configure Apple signing

The default build uses an ad hoc signature. It needs no Apple credentials. macOS may block this download, so enable Developer ID signing for public distribution. The release notes state which signing path ran.

Restrict creation, updates, and deletion of `v*` tags to trusted maintainers with a GitHub tag ruleset. Only tag reviewed commits. The workflow runs the code at the tag.

Under **Settings → Secrets and variables → Actions**, add the following repository secrets for [Developer ID signing](https://docs.github.com/en/actions/how-tos/deploy/deploy-to-third-party-platforms/sign-xcode-applications) and [Apple notarization](https://developer.apple.com/documentation/security/customizing-the-notarization-workflow).

| Secret | Value |
| --- | --- |
| `MACOS_CERTIFICATE_BASE64` | Base64 of a password-protected `.p12` containing one Developer ID Application certificate and its private key |
| `MACOS_CERTIFICATE_PASSWORD` | Password used to export the `.p12` |
| `APPLE_API_KEY_BASE64` | Base64 of the App Store Connect team API key file (`.p8`) |
| `APPLE_API_KEY_ID` | Key ID for that team key |
| `APPLE_API_ISSUER_ID` | Issuer ID for that team key |

On macOS, `base64 -i /path/to/file | pbcopy` copies an encoded value to the clipboard. Keep the original files and encoded values out of the repository.

Set the Actions **variable** `MACOS_SIGNING` to `true` to enable signing for tag pushes. The signing step imports the certificate into a temporary keychain, signs with the hardened runtime, submits to Apple, staples the accepted ticket, and checks Gatekeeper. Missing credentials or a failed check stop publication. Pull requests, branch pushes, and manual runs skip this step.

## Publish

1. Set the package version in `Cargo.toml`. Run `cargo check` to refresh `Cargo.lock`, review both files, and merge the change into `main`.
2. Wait for the checks on `main` to pass and inspect the build artifact. In a clean checkout, confirm the local commit matches the tested commit before creating the tag.

   ```sh
   git rev-parse HEAD
   ```

   ```sh
   tag="v$(./scripts/bundle-macos.sh --version)"
   git tag -a "$tag" -m "MacTreeSize $tag"
   git push origin "refs/tags/$tag"
   ```

3. Check the [Releases page](https://github.com/ariqpradipa/MacTreeSize/releases) for the versioned ZIP, `SHA256SUMS`, and signing status.

Only the publish job receives `contents: write` through GitHub's built-in token. It downloads the verified artifact, checks the checksum and the tag's current commit, then creates the release. No personal access token is needed.

For transient failures, rerun the failed jobs from Actions. If an upload was interrupted, check for a draft release before retrying. If the code needs a fix, increment the version and create a new tag. Keep published tags immutable.
