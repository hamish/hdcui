# GPUI Cross Platform Demo

A small [GPUI](https://gpui.rs) application that runs natively on Windows, macOS and Linux and in a web browser (WebAssembly) from one shared Rust codebase. It also holds the build pipeline: GitHub Actions for CI, nightly builds and tagged releases.

The app itself is deliberately simple. It exists to prove the architecture and the packaging and release pipeline, which later GPUI projects can copy.

The app has a toolbar (Home, Settings), a text input, a button that shows what you typed, a settings view with a light/dark theme toggle, and build information (version, git commit, profile, build time, target). The build information is also in the footer of every view.

- [Platform support and verification status](#platform-support-and-verification-status)
- [Development setup](#development-setup)
- [Build instructions](#build-instructions)
- [Project layout](#project-layout)
- [CI, nightly builds and releases](#ci-nightly-builds-and-releases)
- [Running a downloaded build](#running-a-downloaded-build)
- [Platform limitations](#platform-limitations)
- [Outstanding limitations and technical debt](#outstanding-limitations-and-technical-debt)
- [Licences](#licences)

## Platform support and verification status

Targets: Windows x64, macOS ARM64 and Intel, Linux x64 and ARM64, and the browser (`wasm32-unknown-unknown`).

"Compiles" does not mean "runs". This table says what has actually been checked.

| Platform | Compiles in CI | Packaged in CI | Started and used |
|---|---|---|---|
| macOS ARM64 | Cross-built on an Intel runner (no tests run) | Yes, once CI has run (see below) | Yes, on a development Mac: the debug build was used (typing, button, settings view) and a packaged `.app` was launched |
| macOS Intel | Yes (earlier CI runs) | Yes (earlier CI runs; not re-checked in the final validation) | No |
| Windows x64 | Yes | Yes (package contents and checksum verified) | No |
| Linux x64 | Yes | Yes (package contents and checksum verified) | No |
| Linux ARM64 | Yes | Yes (package contents and checksum verified) | **Partly.** Started in an Ubuntu 22.04 container (see below): it opens a window and keeps running, but the window contents rendered black with a software GPU |
| Web (WASM) | Yes | Yes | Yes, in headless Chrome (CI smoke test checks it starts; typing, button and view switching were checked by driving Chrome from a script) |

Not checked anywhere: the app on a real Windows or Linux desktop with a real GPU, Firefox and Safari, a real GPU in the browser (headless Chrome used a software WebGL2 renderer), and any desktop build on Windows or Linux.

### Final validation results (23 December 2026)

Checked against the packages that CI built from commit `47512b0` (nightly run), downloaded and unpacked:

- **Checksums:** every `.sha256` file verifies.
- **Contents:** each package has the executable (correct file type and CPU: ELF x86-64, ELF aarch64, PE x86-64), `BUILD_INFO.txt`, `README.txt`, `LICENSE.txt` and `THIRD_PARTY_NOTICES.txt`. Linux executables keep their executable bit.
- **Web package:** the unpacked site passes the headless-Chrome startup check (graphics initialised, no errors, placeholder removed).
- **Linux ARM64 runtime test:** run on an Apple Silicon Mac in an `ubuntu:22.04` container with only the runtime libraries listed below, a virtual X display (Xvfb), a window manager and Mesa's software Vulkan driver (llvmpipe). All shared libraries resolved, the process kept running, and X reported a window titled "GPUI Cross Platform Demo" (720x480). **The window's contents were black**, even after mouse and keyboard input. A reference Vulkan program (`vkcube`) rendered correctly in the same setup, so this is not just a screenshot limitation. It is **unresolved**. A second run with the new desktop logger (`RUST_LOG=info`) showed no rendering errors: GPUI selected the llvmpipe Vulkan adapter, it passed GPUI's configuration test, and nothing was logged after that. The log did show that GPUI chose a 32-bit ARGB window visual and reported "compositor present: true" in a setup that had a window manager (openbox) but no compositing manager. One untested hypothesis is that an ARGB window on an X server with no real compositor appears black; a run with `xcompmgr` to test this hung in the container, so it is unconfirmed. The other possibilities are a llvmpipe-specific problem or a real rendering bug on Linux. It needs a check on a real Linux desktop with a real GPU (see `RUST_LOG=debug`).
- **macOS packages:** not re-validated from CI in this round. No macOS runner was available (both the cross-built ARM64 job and Intel job were cancelled while queued). The macOS ARM64 package built locally was unpacked and launched on a Mac, and an earlier cross-built ARM64 CI binary was started on a Mac.
- **Windows:** the package is structurally correct, but the app has not been started on Windows. Validation found that the release `.exe` was a console program, which would open a terminal window behind the app. Release builds now use the Windows GUI subsystem (`src/main.rs`). This fix compiles only on Windows, so it has not yet been confirmed by a CI run.

**macOS ARM64 in CI is cross-built.** The repository owner's GitHub Actions budget is used up (until about early January 2027), and GitHub did not provide an Apple Silicon runner: those jobs queued for 15 minutes and were cancelled. So the `aarch64-apple-darwin` target is built on the Intel runner (`macos-15-intel`). CI runs Clippy and a release build for it but **cannot run its tests or start the app**, because an Intel machine cannot execute an ARM binary. The ARM64 macOS package is therefore built but not exercised by CI; only the developer's own Mac has run it. Once an Apple Silicon runner is available, switch the two matrix entries back to `os: macos-15` (in `ci.yml` and `build-packages.yml`) and remove `test: false`.

## Development setup

### Rust

Install [rustup](https://rustup.rs/). The repository pins the toolchain in `rust-toolchain.toml` (currently **1.100.1**, with `rustfmt`, `clippy` and the `wasm32-unknown-unknown` target), and rustup installs it on first use. GPUI 0.3.0 needs Rust 1.100 or newer; older compilers fail inside `gpui-macros`.

### GPUI prerequisites by OS

- **macOS:** Xcode with the **Metal toolchain**. If the build fails with `cannot execute tool 'metal' due to missing Metal Toolchain`, run `xcodebuild -downloadComponent MetalToolchain` (a download of several hundred MB).
- **Windows:** the MSVC build tools (Visual Studio Build Tools with the C++ workload) and the Windows SDK.
- **Linux (Debian/Ubuntu):**

  ```sh
  sudo apt install build-essential pkg-config libfontconfig-dev libwayland-dev \
    libx11-xcb-dev libxcb-randr0-dev libxcb-xfixes0-dev libxkbcommon-dev \
    libxkbcommon-x11-dev libvulkan1 mesa-vulkan-drivers
  ```

  This is the list GPUI's own CI uses, plus the Vulkan loader. Install your GPU's Vulkan driver separately.

### Browser build

- [Trunk](https://trunk-rs.github.io/trunk/): `cargo install trunk --locked` (CI uses 0.21.14).
- The `wasm32-unknown-unknown` target (installed by `rust-toolchain.toml`).
- Trunk downloads `wasm-bindgen` and `wasm-opt` itself, matching `Cargo.lock`.

## Build instructions

### Desktop (Windows, macOS, Linux)

The commands are the same on every OS:

```sh
cargo run                  # build and run a debug build
cargo build --release      # optimised build in target/release/
```

Desktop builds log warnings and errors to the terminal. Set `RUST_LOG=info` (or `debug`, or `gpui=debug`) for more detail when diagnosing a problem, for example `RUST_LOG=debug cargo run`. The browser build logs to the browser console.

To build a specific target, add it first, for example `rustup target add aarch64-apple-darwin`, then `cargo build --release --target aarch64-apple-darwin`. Cross-compiling needs that platform's native libraries, so use a native machine or CI runner where you can.

### Browser (WebAssembly)

```sh
trunk serve                # dev server at http://localhost:8080, rebuilds on change
trunk build --release      # static site in dist/
```

`dist/` is a self-contained static site (`index.html`, one `.js` and one `.wasm` file), about 9 MB uncompressed (about 3 MB gzipped, so enable compression on the server). It can be hosted on GitHub Pages, Cloudflare Pages, Netlify, S3-style static hosting or any HTTPS web server. Serve it over HTTPS (or `localhost`). No special headers are needed, because the build is single-threaded.

To check a production build the way CI does:

```sh
trunk build --release
node scripts/web-smoke.mjs dist     # needs Chrome; set CHROME_BIN if it is not on your PATH
```

### Checks

```sh
cargo fmt --all -- --check
cargo clippy --all-targets --all-features -- -D warnings
cargo clippy --target wasm32-unknown-unknown --all-features -- -D warnings
cargo test
```

## Project layout

```text
Cargo.toml, Cargo.lock      Dependencies (the lockfile is committed; CI uses --locked)
rust-toolchain.toml         Pinned Rust version, components and wasm target
build.rs                    Embeds git commit, build time, profile and target
Trunk.toml, web/index.html  Browser build entry (Trunk reads web/index.html)
assets/fonts/               Bundled IBM Plex Sans (used on every platform)
src/
  lib.rs                    Shared library
  main.rs                   Desktop entry point; on web it re-exports the wasm start function
  app.rs                    Root view: toolbar, active view, footer; shared startup (launch)
  model.rs                  Platform-independent state (no GPUI types; unit-tested)
  build_info.rs             Build metadata (unit-tested)
  text_input.rs             Single-line text field (GPUI has no built-in one)
  views/home.rs, settings.rs
  platform/desktop.rs       Desktop startup
  platform/web.rs           Browser startup
scripts/
  package.py                Builds the distributable archives and checksums
  collect-release.sh        Gathers release packages, checks all platforms, writes SHA256SUMS
  web-smoke.mjs             Headless-Chrome startup check for the web build
.github/
  workflows/                ci.yml, nightly.yml, release.yml, build-packages.yml (reusable)
  actions/                  setup (Rust, native deps, cache), install-trunk
```

All UI and logic is shared. Only `src/platform/` and `main.rs` differ between desktop and web.

### Why these choices

- **Published GPUI crates, no git dependency.** `gpui`, `gpui_platform` and `gpui_platform_web` 0.3.0 are on crates.io, so the project pins them through `Cargo.lock`.
- **Single-threaded web build.** GPUI's web backend is multithreaded by default, which needs nightly Rust and cross-origin isolation headers. This project disables that default (`default-features = false`, `gpui_platform::single_threaded_web()`) so it builds on stable and hosts anywhere. If you enable threads later, you must serve `Cross-Origin-Opener-Policy: same-origin` and `Cross-Origin-Embedder-Policy: require-corp`.
- **Bundled font.** The browser canvas cannot use system fonts, so the same font is bundled and used on every platform.
- **Custom text input.** GPUI has no built-in text field. `src/text_input.rs` is adapted from GPUI's official `input` example.
- **Why `main.rs` re-exports `start` on web.** The browser binary has no `main`. Without a reference to the library's `#[wasm_bindgen(start)]` function the linker drops it and Trunk produces an empty (399-byte) `.wasm`.
- **`macos-15` and `ubuntu-22.04` runners.** Linux builds on 22.04 so the binaries run on older glibc versions.

### Build information

`build.rs` embeds these values at compile time, identically on desktop and web: version (`Cargo.toml`), git commit (short SHA, with `-dirty` for uncommitted changes), build profile, UTC build time and target triple. They appear in the Settings view and the footer. Only these values are read; no CI environment variables or secrets are embedded. Set `SOURCE_DATE_EPOCH` for a fixed timestamp.

## CI, nightly builds and releases

| Workflow | Trigger | What it does |
|---|---|---|
| `ci.yml` | push to `main`, pull requests, manual | Format check; per desktop target: Clippy (`-D warnings`), tests (not for cross-built macOS ARM64), release build, binary uploaded as `ci-<target>` (7 days); web: Clippy, Trunk build, Chrome smoke test, site uploaded as `ci-web` |
| `nightly.yml` | 18:00 UTC daily (04:00 Brisbane, AEST), manual | Builds and packages every platform and the web site |
| `release.yml` | tag `v*` | Validates, builds and packages every platform, publishes a GitHub Release |
| `build-packages.yml` | called by the two above | Reusable: builds and packages all targets, uploads artifacts |

All matrix jobs use `fail-fast: false`, so each platform reports its own result. Third-party actions are pinned to commit SHAs. Workflows run with read-only permissions, and only the release `publish` job can write (`contents: write`). Cargo is cached with `Swatinem/rust-cache`, keyed on OS, Rust version, `Cargo.lock` and target.

Unit tests run on every desktop target except macOS ARM64 (cross-built). No CI job starts the desktop application yet (see [technical debt](#outstanding-limitations-and-technical-debt)).

### Nightly builds

- Scheduled workflows only run from the default branch (`main`), so nothing runs nightly until the work is merged there. GitHub also disables scheduled workflows after 60 days without repository activity.
- Each build is labelled `nightly-YYYYMMDD-<short sha>`. Nightly builds never create a release.
- **Retention** defaults to 14 days. Change it for scheduled runs by setting the repository variable `NIGHTLY_RETENTION_DAYS` (Settings, Secrets and variables, Actions, Variables). For a manual run, the `retention_days` input overrides it.
- **Run one manually:** Actions tab, Nightly, Run workflow, or `gh workflow run nightly.yml` (add `-f retention_days=3`).
- **Download the artifacts:**
  - In the browser: open the workflow run; artifacts are listed at the bottom.
  - With the CLI: `gh run list --workflow nightly.yml`, then `gh run download <run-id>`.
  - Artifacts: `package-<target>` (one per desktop platform, an archive and its `.sha256`), `package-web` (zip of the site) and `web-site` (the plain site directory).

### Making a release

1. Set the new version in `Cargo.toml` (`version = "0.2.0"`) and let `Cargo.lock` update (`cargo build`).
2. Merge that change to `main` through a pull request.
3. Tag the merged commit and push the tag:

   ```sh
   git switch main && git pull
   git tag v0.2.0
   git push origin v0.2.0
   ```

4. The release workflow then:
   - checks the tag looks like `vMAJOR.MINOR.PATCH` (an optional suffix such as `-rc.1` is allowed and marks a pre-release);
   - checks the tag matches the `Cargo.toml` version and that the tagged commit is on `main`;
   - runs format, Clippy and tests;
   - builds and packages all five desktop targets and the web site;
   - refuses to continue if **any** platform package is missing;
   - writes `SHA256SUMS`, verifies it, and creates the GitHub Release with every package attached and release notes: a downloads table followed by notes GitHub generates from the merged pull requests and commits since the previous release.

If validation or any build fails, no release is created. Fix the problem, delete the tag (`git push origin :refs/tags/v0.2.0` and `git tag -d v0.2.0`) and tag again.

### Downloading a release

Releases are listed on the repository's **Releases** page. Each has one package per platform and a `SHA256SUMS` file. To verify, put the packages and `SHA256SUMS` in one folder and run:

```sh
sha256sum -c SHA256SUMS --ignore-missing      # Linux (macOS: shasum -a 256 -c SHA256SUMS --ignore-missing)
```

### Package formats

| Platform | Package | Contents |
|---|---|---|
| Windows x64 | `.zip` | `gpui-cross-platform.exe`, notices |
| macOS ARM64 / Intel | `.zip` | `GPUI Cross Platform Demo.app` bundle, notices |
| Linux x64 / ARM64 | `.tar.gz` | `gpui-cross-platform`, notices |
| Web | `.zip` | the static site (`index.html`, `.js`, `.wasm`), notices |

Every package contains a top-level folder, `BUILD_INFO.txt` (version, commit, target, time), a short `README.txt` with run instructions, `LICENSE.txt` and `THIRD_PARTY_NOTICES.txt`. The version, commit and time are also inside the binary (Settings view).

## Running a downloaded build

- **Windows:** unzip and run `gpui-cross-platform.exe`. The build is unsigned, so SmartScreen may warn ("More info", then "Run anyway").
- **macOS:** unzip and open `GPUI Cross Platform Demo.app`. The app is not signed or notarised, so Gatekeeper blocks it at first. Right-click the app and choose Open, or run `xattr -dr com.apple.quarantine "GPUI Cross Platform Demo.app"`.
- **Linux:** `tar -xzf <file>.tar.gz`, then `./gpui-cross-platform`. Needs a Wayland or X11 session and a Vulkan driver. Runtime libraries on Debian/Ubuntu (from GPUI's documented requirements; not yet confirmed on a clean machine): `libfontconfig1 libwayland-client0 libxkbcommon0 libxkbcommon-x11-0 libxcb1 libvulkan1`.
- **Web:** unzip and serve the folder with any static server, for example `python3 -m http.server -d <folder>`, then open `http://localhost:8000`. Do not open `index.html` straight from disk.

## Platform limitations

- **GPUI is pre-1.0.** APIs change between releases, so this project pins `0.3.0` through `Cargo.lock`. GPUI follows the latest stable Rust and has no minimum supported Rust version, so expect the pinned toolchain to move.
- **Graphics back ends:** Metal (macOS), Direct3D 11 (Windows), Vulkan through wgpu (Linux), and WebGPU or WebGL2 in the browser. The web build tries WebGPU first and falls back to WebGL2. In the WebGL2 fallback, subpixel text antialiasing is disabled.
- **Browser compatibility:** a browser with WebGPU or WebGL2 and WebAssembly is required. Only Chrome has been tested. Firefox and Safari should work if they provide WebGL2 but this is unverified. If graphics are unavailable, the page shows an error message instead of the app.
- **Browser behaviour:** the app draws to a canvas, so browser features such as find-in-page, text selection of the UI and browser spell-check do not apply. Clipboard and IME behaviour in the text field come from GPUI's web backend and have not been tested beyond typing.
- **Keyboard shortcuts** in the text field use Cmd on macOS and Ctrl elsewhere (select all, copy, cut, paste).
- **macOS ARM64 is cross-compiled in CI** (see above). Cross-compiling between macOS architectures works with GPUI; it was also checked locally by building the Intel target on an Apple Silicon Mac.
- **macOS builds** need the Metal toolchain installed (see above), including on CI runners where it is missing.
- **Linux:** needs Wayland or X11 plus Vulkan at runtime. Builds use Ubuntu 22.04 to keep glibc requirements low, but the minimum supported distribution has not been tested.
- **No signing or notarisation.** Windows and macOS builds are unsigned. Signing needs certificates and secrets (a Windows code-signing certificate; an Apple Developer ID certificate and notarisation credentials) that are not part of this repository, and they must never be committed. They would be added to the release workflow as repository secrets.
- **Not implemented:** native menus (the toolbar is drawn in the window), file access and other platform services.

## Outstanding limitations and technical debt

1. **macOS ARM64 is cross-built and untested in CI** (account budget used up, no Apple Silicon runner). Switch back to a native runner when one is available, which also restores its tests.
2. **Desktop apps are not started in CI,** and the one Linux runtime test shows a black window with a software GPU (see validation results). Investigate on real hardware, using `RUST_LOG=debug`. A Linux smoke test under a virtual display could then be added to CI.
3. **Release workflow is untested end to end.** The packaging, checksum and platform-check scripts were tested, and the build workflow it calls ran, but no release has been published, so the final `gh release create` step has not run.
4. **Nightly schedule untested.** It cannot fire until the workflow is on `main`.
5. **Browser testing is limited** to headless Chrome with software rendering.
6. **No automated deployment of the web build** (for example to GitHub Pages). The static site is attached to releases and nightly runs.
7. **Packaging is basic:** no MSI, DMG, AppImage, signing or notarisation.
8. **The text input is a trimmed copy of GPUI's example,** with no undo, no word movement and no multi-line support.
9. **The font is bundled in the binary**, adding to size (about 0.2 MB); system fonts are not used on desktop.

## Licences

The project is licensed under Apache-2.0 (`LICENSE`). The bundled IBM Plex Sans font is under the SIL Open Font License 1.1 (`assets/fonts/IBM-Plex-OFL.txt`), and `src/text_input.rs` is adapted from GPUI's Apache-2.0 `input` example. Both notices are included in every package.
