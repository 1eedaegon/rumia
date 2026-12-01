# Contributing to Rumia

A useful first contribution is a device report. Open an issue with the app framework, exact OS and device model, dependency versions, steps, and the result you observed. A screenshot of the native surface helps, especially when an Android notification stays ongoing instead of being promoted. Remove personal notifications and identifiers before attaching a recording.

## Choose a repository

| Change | Repository |
| --- | --- |
| Dioxus integration, shared examples, site or compatibility reports | [Rumia](https://github.com/1eedaegon/rumia/issues) |
| Activity contract, Rust validation, platform behavior | [liveactivity-rs](https://github.com/1eedaegon/liveactivity-rs/issues) |
| Tauri commands, permissions, TSX, React or setup CLI | [tauri-plugin-live-activity](https://github.com/1eedaegon/tauri-plugin-live-activity/issues) |

## Run locally

Use Rust 1.96, Python 3, Chrome or Chromium, and cargo-llvm-cov with the llvm-tools-preview Rust component. Run these from the repository root.

```sh
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo llvm-cov --locked --fail-under-lines 80
python3 docs/build.py
cargo test --locked --manifest-path tests/checks/Cargo.toml --test pages
cargo test --locked --manifest-path tests/checks/Cargo.toml --test browser
python3 -m http.server 8000 --bind 127.0.0.1 --directory target/pages
```

The browser test drives your installed browser. If it is not in a standard location, set CHROME_BIN to its executable path. The test saves screenshots under target/design-review. Edit the guide articles in docs/pages. The build inserts code directly from example files. The site test compares published code with the example files. CI also packs the npm package and runs the Tauri example’s JavaScript tests.

Add a failing test for a behavior change, implement it, and include the test results in your PR. For mobile changes, include the platform, target triple, build command, and observed device behavior. State whether the result came from a simulator, emulator, or physical device. Keep edits to the public contract in the engine repository.

## Submit the change

Fork Rumia, create a branch, and open a pull request against main. Explain the behavior before and after, list the checks you ran, and link the related issue if there is one. Contributions use the repository’s MIT OR Apache-2.0 license. GitHub Actions runs host and documentation checks on pull requests and publishes the static site after checks pass on main.

Maintainers can also run **iOS simulator delivery** and **Android emulator delivery** from the Actions tab. These build the native example and exercise its UI on an isolated runner.

## Publish to npm

CI packs `@1eedaegon/rumia`, installs the tarball in the Tauri example, and runs the CLI, TypeScript, and SDK checks.

A successful push to `main` tags the first release with the version in `package.json` (currently `0.1.0`). Later releases use the highest change since the last stable tag.

| Commit | Version change |
| --- | --- |
| `!` after the type or scope, or a `BREAKING CHANGE:` footer | Major |
| `feat` | Minor |
| `fix`, `perf`, `refactor`, `revert`, `docs` | Patch |
| Other types, including `ci`, `test`, and `chore` | None |

Actions updates the npm manifest and example lockfile together, pushes the version commit and tag, then tests the tagged source. It publishes the tested tarball to npm and creates a GitHub Release. To retry a tagged release, run `gh workflow run checks.yml --ref v<version>`. A retry verifies the integrity of an already published version.

In the npm package settings, allow GitHub Actions to publish for owner `1eedaegon`, repository `rumia`, and workflow `checks.yml`. Leave the environment blank. If the package has no settings page yet, publish the tagged run’s `rumia-npm/rumia.tgz` artifact once from an authenticated npm CLI, configure trusted publishing, and retry the tag. [npm trusted publishing](https://docs.npmjs.com/trusted-publishers/)
