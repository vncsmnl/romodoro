# Release

## Publish

1. Check the version in `Cargo.toml` (and that `Cargo.lock` is up to date).
2. In `CHANGELOG.md`, move the content of `## [Unreleased]` to `## [x.y.z] - YYYY-MM-DD`.
3. Commit and push.
4. Create and push the tag:

   ```bash
   git tag vx.y.z
   git push origin vx.y.z
   ```

The run fails before it compiles if the tag differs from the version in `Cargo.toml` or if the section is missing from `CHANGELOG.md`.

## Rehearse

In Actions, run the **Release** workflow manually (`workflow_dispatch`). It does everything except publish, and accepts notes that are still under `[Unreleased]`. The packages are kept as artifacts of the run.

## What is built

If Inno Setup is not on the runner, the workflow installs version 6.7.1 from Chocolatey.

| Package | Runner |
|---|---|
| Windows x64 and x86 installers | `windows-2025` |
| Windows arm64 installer | `windows-11-arm` |
| Linux x64 and arm64 `.deb`, `.rpm` and `tar.gz` | `ubuntu-22.04`, `ubuntu-22.04-arm` |
| macOS x64 and arm64 `.dmg` and `tar.gz` | `macos-15-intel`, `macos-15` |
| WinGet manifests (`.zip`) | `windows-2025` |

Each package has a `.sha256`, and every package that contains the app includes the `LICENSE` (MIT). The run fails if:

- the executable is larger than 10 MB on Windows, or 15 MB on Linux and macOS;
- a Windows installer does not install, upgrade and uninstall as expected;
- a Unix package loses the executable bit;
- one of the Linux or macOS package tests below fails.

### Linux and macOS package tests

- **`.deb` and `.rpm`:** `installer/tests/verify-linux-packages.sh` installs each one in clean containers (Ubuntu 22.04, Debian 12, Fedora 43 and openSUSE Leap 16) with only the required dependencies, waits for the app window, and uninstalls. This covers x64 and arm64.
- **`.dmg`:** `installer/tests/verify-macos-dmg.sh` mounts the image, checks the signature, architecture and version, and opens the app copied from it.

The app loads the X11 and Wayland libraries only when it opens, so they do not appear in `ldd`. If an update of Slint or winit starts to use another library, add it to `packaging/linux/control.template` and `packaging/linux/romodoro.spec`.

To repeat the Linux test on your machine, with Docker running and the packages in `dist`:

```bash
bash installer/tests/verify-linux-packages.sh dist x64 x.y.z
```

## WinGet

The release validates the manifests with `winget validate`, and installs winget from the `Microsoft.WinGet.Client` module if the runner does not have it. Without validation the run fails, also in the manual rehearsal.

The release attaches the manifests. Each version enters the public catalog through a pull request in `microsoft/winget-pkgs`, which a moderator has to approve. The **WinGet** workflow opens it after every release, and checks once a day whether the latest release is missing. It does nothing until the first version, submitted by hand, is in the catalog, and it does not open a second pull request for a version whose first one was closed.

It needs a secret named `WINGET_TOKEN`: a classic GitHub token with only the `public_repo` scope, because fine-grained tokens cannot open pull requests in repositories of other owners. When it expires, the workflow fails; create another one and replace the secret. GitHub also turns off the daily check after 60 days without activity in the repository; it still runs after each release.

Once the version is in the catalog:

```powershell
winget install --id vncsmnl.Romodoro -e
```

## Upgrading from 0.4.0

The three installers use the same `AppId`. The x86 installer keeps 64-bit mode on 64-bit Windows, as it did up to 0.4.0, so that it does not create a second installation.

The installer test seeds the old files and the 0.4.0 uninstall key, and checks that there is still only one installation, in the same folder. It does not run the old installer: an upgrade over a real 0.4.0 is not tested.

## Open items

- **Ubuntu 22.04:** GitHub temporarily interrupts these runners on March 23 and 30 and April 6 and 13, 2027, and removes them on April 17, 2027 ([notice](https://github.com/actions/runner-images/issues/14254)). Before that, build Linux in a 22.04 container or move to 24.04, which raises the minimum glibc to 2.39.
- **Signing:** the Windows installer, the `.deb` and the `.rpm` are not signed, and the macOS app has only an ad hoc signature.
