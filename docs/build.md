# Build and release guide

## Dependencies

Use a Windows x64 machine with Node.js 24, npm, a current stable Rust toolchain, and the Microsoft Edge WebView2 runtime. For the default MSVC target, install the C++ desktop workload and a Windows SDK. See [Tauri prerequisites](https://v2.tauri.app/start/prerequisites/).

This release was also built locally using Rust 1.100.1 for x86_64-pc-windows-gnu and MSYS2 UCRT64 GCC. For that toolchain, put the UCRT64 bin directory before other compilers in PATH and confirm that gcc, ar and windres are available. The GitHub workflow runs on Windows with the default Rust target. Different toolchains and installer timestamps can produce different binary hashes.

## Verify

Run from the repository root in PowerShell. The browser tests require Chrome. Set BROWSER_CHANNEL to msedge for a local Edge installation.

```powershell
npm ci
npm test
npm run test:ui
npm run build
cargo fmt --manifest-path src-tauri/Cargo.toml --check
cargo test --manifest-path src-tauri/Cargo.toml --release --features custom-protocol --locked
```

Most tests use temporary folders and a fake desktop bridge. Six diagnostic tests are ignored in the standard suite. The GitHub probe downloads a public example to a temporary folder. The inventory diagnostic reads local skills and logs, storing its cache in a temporary database. The conversation diagnostic enumerates eligible Codex windows and compares two fresh snapshots of the window, document and composer identities. It does not focus the conversation, read draft contents or press keys. Three additional manual tests exercise a dedicated Wallpaper Engine window, animated JPEG capture and a disposable signed Codex instance over a pipe. The latter can use SKILLBOX_ISOLATED_VIDEO to name a local test video and alternate it with an installed stock scene in a synthetic empty editor fixture. Use an isolated home, app data and fresh profile. The test requests Browser.close. Verify the test instance has stopped before discarding its profile. Only run them in a prepared test environment after reviewing the ignored test and its cleanup steps.

```powershell
cargo test --manifest-path src-tauri/Cargo.toml --locked --release --features custom-protocol github_probe -- --ignored
```

## Build

```powershell
npm run tauri -- build --ci --bundles nsis
npm run demo
```

With the default Cargo target directory, the executable and installer are under src-tauri/target/release and its bundle/nsis subdirectory. If CARGO_TARGET_DIR is set, use its release subdirectory instead. The standalone UI demo is generated under dist-demo. The UI test suite additionally builds a temporary, offline demo and checks two independent drafts without network access. It imports only the fictional fixture and the UI, runs with a restrictive content security policy and uses an in-memory store.

## Prepare a public release

1. Keep the versions in package.json, package-lock.json, src-tauri/Cargo.toml, src-tauri/Cargo.lock and src-tauri/tauri.conf.json in sync. Check the third-party notices and the license for the actual loader version.
2. For public binaries, remap local directory prefixes with the Rust compiler's --remap-path-prefix option. Put the most specific mapping last. If the working path includes spaces, use CARGO_ENCODED_RUSTFLAGS. Inspect the final executable and extracted installer for build paths before distribution.
3. The portable ZIP contains skillbox.exe, WebView2Loader.dll when dynamically linked, LICENSE.txt, THIRD_PARTY.txt and 使用说明.md. Preserve their relative paths. Do not add data from an installed copy. The NSIS packager can set its own three-byte bundle-type marker in the installed executable.
4. Create the source archive from the verified tag using git archive. Include source, lockfiles, build configuration, tests, illustrations and the full GPL text. The source archive must correspond to the published binaries. Keep the fixture data separate from personal backups.
5. Verify the archives and compute SHA-256 checksums for the setup executable, portable ZIP, source ZIP and offline HTML. Download the published assets again and compare their digests.

```powershell
git archive --format=zip --prefix=SkillBox-2.2.0/ --output=SkillBox-2.2.0-Source.zip v2.2.0
Get-FileHash -Algorithm SHA256 -LiteralPath .\SkillBox-2.2.0-Setup.exe
```

See [the Windows workflow](../.github/workflows/windows.yml) for the checks run on changes to main. Publishing a release is separate from the build job.
