# Cross-Platform GPUI Application and Automated Build Pipeline

## 1. Objective

Create a minimal, production-oriented Rust application using GPUI that can be built and distributed across desktop platforms and run directly in a web browser using WebAssembly (WASM).

The project must support:

- Windows desktop.
- macOS desktop (Apple Silicon and Intel).
- Linux desktop.
- WebAssembly running in a browser.
- Automated builds using GitHub Actions.
- Automated nightly builds.
- Versioned releases.
- Downloadable build artifacts for each supported platform.
- Optional automated deployment of the browser version.

The initial application should be deliberately simple. The primary objective is to establish and validate the cross-platform application architecture and build pipeline, rather than implement substantial application functionality.

## 2. Technical requirements

### 2.1 Core technologies

| Component | Technology |
|---|---|
| Programming language | Rust |
| Desktop UI | GPUI |
| Browser UI | GPUI WebAssembly support |
| Browser compiler target | wasm32-unknown-unknown |
| WASM bindings/build | Follow current GPUI-recommended tooling |
| Browser development server | Trunk, if supported by current GPUI integration |
| Build automation | GitHub Actions |
| Dependency management | Cargo |
| Source control | GitHub |

Use stable Rust by default.

Do not use the Rust nightly compiler unless required by a specific GPUI feature, such as a multithreaded WebAssembly configuration.

### 2.2 GPUI dependency

Use the official GPUI project:

https://github.com/zed-industries/zed

https://github.com/zed-industries/gpui

https://gpui.rs/

Before implementation:

1. Check the current GPUI repository and official documentation.
2. Identify the current recommended method for creating an independent GPUI application.
3. Confirm the supported desktop and WebAssembly targets.
4. Identify platform-specific dependencies.
5. Identify any differences between single-threaded and multithreaded WASM support.
6. Use current, documented APIs and examples.

Do not assume that APIs or build instructions from older GPUI examples remain valid.

Prefer published GPUI crates where practical. If the current web integration requires a Git dependency or workspace integration, document the reason and pin the dependency to a known revision.

## 3. Application requirements

Build a minimal demonstration application.

### 3.1 Main window

The application should contain:

- Application title: `GPUI Cross Platform Demo`.
- A main application window.
- A simple menu or toolbar.
- A text input field.
- A button.
- A settings panel or secondary view.
- A display of the application version.
- A display of the Git commit identifier.

### 3.2 Interaction

Implement the following functionality:

1. The user can enter text.
2. The user can press a button.
3. The application displays the entered text.
4. The application can switch between the main view and settings view.
5. The application displays its build information.

All interactions should work in both desktop and browser versions where the underlying platform supports them.

### 3.3 Shared application code

Keep the application architecture platform-independent wherever possible.

The application logic and reusable UI components should be shared between desktop and browser builds.

Avoid duplicating UI implementations.

Use platform-specific modules only where necessary for:

- Application startup.
- Window creation.
- File access.
- Browser integration.
- Platform-specific services.

## 4. Suggested project structure

Start with the following structure and adjust where required by GPUI's current conventions.

```text
gpui-cross-platform/
├── Cargo.toml
├── Cargo.lock
├── README.md
├── rust-toolchain.toml
├── .gitignore
│
├── src/
│   ├── lib.rs
│   ├── main.rs
│   ├── app.rs
│   ├── build_info.rs
│   │
│   ├── views/
│   │   ├── mod.rs
│   │   ├── home.rs
│   │   └── settings.rs
│   │
│   └── platform/
│       ├── mod.rs
│       ├── desktop.rs
│       └── web.rs
│
├── web/
│   ├── index.html
│   └── main.rs
│
└── .github/
    └── workflows/
        ├── ci.yml
        ├── nightly.yml
        └── release.yml
```

This is a logical starting structure, not a requirement to introduce unnecessary abstractions.

Keep the number of dependencies small.

## 5. Platform support

### 5.1 Desktop targets

Initially support the following targets:

| Operating system | Rust target | Architecture |
|---|---|---|
| Windows | x86_64-pc-windows-msvc | x86_64 |
| macOS | aarch64-apple-darwin | ARM64 |
| macOS | x86_64-apple-darwin | Intel |
| Linux | x86_64-unknown-linux-gnu | x86_64 |
| Linux | aarch64-unknown-linux-gnu | ARM64 |

Use native GitHub Actions runners wherever practical.

Suggested runners:

- Windows: windows-latest
- macOS ARM64: macos-latest
- macOS Intel: macos-15-intel, subject to current availability
- Linux x64: ubuntu-latest
- Linux ARM64: an appropriate GitHub-hosted ARM64 runner, subject to availability

Do not assume all runner labels are permanently available. Verify them before implementation.

### 5.2 Linux dependencies

Install the native libraries required by the current GPUI version.

Investigate dependencies including:

- build-essential
- pkg-config
- Fontconfig
- Wayland development libraries
- X11/XCB development libraries
- Vulkan or other required graphics dependencies

Document runtime library requirements.

Test against the oldest Linux distribution intended to be supported.

### 5.3 Browser target

Support:

`wasm32-unknown-unknown`

The browser build must:

- Load from a normal HTTPS website.
- Render the GPUI application inside a browser page.
- Accept keyboard and mouse input.
- Display the same application content as the desktop version.
- Display build information.
- Avoid requiring a separate application backend merely to render the interface.

Investigate the currently supported GPUI WebAssembly rendering backend.

Support WebGPU and WebGL2 as appropriate to the current GPUI implementation.

Prefer a single-threaded WASM implementation initially to avoid unnecessary cross-origin isolation requirements.

Document browser compatibility and any graphics API requirements.

## 6. Browser build and hosting

The browser build must produce a static website.

Expected output:

```text
dist/
├── index.html
├── application.js
├── application_bg.wasm
└── supporting-assets/
```

Actual filenames will depend on the chosen build tooling.

Investigate Trunk and the current GPUI browser build process.

The browser build should be runnable locally using a development server.

Provide documented instructions similar to:

```bash
trunk serve
```

Use the actual command required by the selected GPUI integration.

Production builds should produce a self-contained static deployment directory.

The output must be suitable for hosting on:

- GitHub Pages
- Cloudflare Pages
- Netlify
- An ordinary HTTPS web server
- S3-compatible static website hosting

If multithreaded WASM is introduced later, document and configure the required cross-origin isolation headers.

## 7. GitHub Actions automation

Create automated workflows for continuous integration, nightly builds and versioned releases.

### 7.1 Continuous integration

Workflow: `.github/workflows/ci.yml`

Triggers:

- Push to main.
- Pull requests.
- Manual workflow dispatch.

Requirements:

1. Check out source code.
2. Install Rust.
3. Install the required compilation target.
4. Install platform dependencies.
5. Cache Cargo dependencies.
6. Run formatting checks.
7. Run Clippy.
8. Run unit tests.
9. Build all desktop targets.
10. Build the WASM target.
11. Report failures independently for each platform.

Use a matrix build.

Set `fail-fast: false` so one failed platform does not prevent other platform builds from completing.

### 7.2 Nightly builds

Workflow: `.github/workflows/nightly.yml`

Triggers:

- Scheduled nightly execution.
- Manual workflow dispatch.

Schedule:

```yaml
schedule:
  - cron: "0 18 * * *"
```

This corresponds to 04:00 Brisbane time (AEST) when UTC+10 applies.

Requirements:

1. Build all desktop targets.
2. Build the WASM application.
3. Package each desktop application.
4. Upload all builds as GitHub Actions artifacts.
5. Upload the browser distribution directory as a separate artifact.
6. Include commit identifier and build timestamp.
7. Preserve artifacts for a configurable retention period.

Nightly builds should not automatically create permanent versioned releases.

### 7.3 Versioned releases

Workflow: `.github/workflows/release.yml`

Trigger:

Git tags matching:

```text
v*
```

For example:

```text
v0.1.0
v0.2.0
v1.0.0
```

Requirements:

1. Build all supported platforms.
2. Run validation.
3. Package all applications.
4. Generate checksums.
5. Publish a GitHub Release.
6. Attach all platform packages.
7. Attach the browser distribution.
8. Generate release notes from the relevant commits.

Use GitHub permissions with least privilege.

Only release builds should have permission to publish releases.

## 8. Packaging

Produce the following initial formats:

| Platform | Package |
|---|---|
| Windows x64 | ZIP containing executable and required assets |
| macOS ARM64 | ZIP containing application bundle |
| macOS Intel | ZIP containing application bundle |
| Linux x64 | tar.gz containing executable and assets |
| Linux ARM64 | tar.gz containing executable and assets |
| Web | Static website ZIP |

Do not simply upload the entire Cargo release directory.

Ensure that:

- Executables are correctly named.
- Required assets are included.
- Directory structures are consistent.
- Build information is embedded.
- Packages can be extracted and executed using documented instructions.

Future packaging improvements may include:

- Windows MSI installer.
- macOS DMG.
- macOS code signing and notarisation.
- Windows code signing.
- Linux AppImage.

These are not required for the initial milestone.

## 9. Build information

Include build metadata in the application.

At minimum:

```text
Application version
Git commit SHA
Build profile
Build timestamp
Target platform
```

Use Cargo environment variables or build-time generation.

Ensure the metadata is available in both desktop and browser builds.

Do not expose secrets or sensitive CI environment information.

## 10. Dependency and build optimisation

Implement:

- Cargo dependency caching.
- Incremental builds where appropriate.
- Reuse of build artifacts where safe.
- Pinned Rust toolchain.
- Cargo.lock committed to source control.
- Reproducible dependency resolution.

Use GitHub Actions cache keys that account for:

- Operating system.
- Rust toolchain.
- Cargo.lock.
- Relevant target architecture.

Avoid introducing complicated build caching until the basic workflow is reliable.

## 11. Testing and validation

### 11.1 Automated tests

Run:

```bash
cargo fmt --all -- --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test
```

Adjust commands for target-specific features and GPUI limitations.

### 11.2 Build validation

Every supported target must compile successfully.

The WASM output must be checked for:

- Successful compilation.
- Correct static asset generation.
- Correct JavaScript/WASM loading.
- Correct application startup.

### 11.3 Runtime testing

Where possible, test the application on actual operating systems.

At minimum verify:

- Windows application starts.
- macOS application starts.
- Linux application starts.
- Browser application loads.
- Text input works.
- Buttons work.
- Settings view works.
- Build metadata is correct.

Compilation alone is not sufficient evidence of platform compatibility.

Document any platforms that cannot be runtime-tested in CI.

## 12. Documentation

Create a README.md containing:

### Project overview

Explain the application and supported platforms.

### Development setup

Document:

- Rust installation.
- GPUI prerequisites.
- Linux dependencies.
- Browser build prerequisites.
- Local desktop execution.
- Local browser execution.

### Build instructions

Provide commands for:

- Windows.
- macOS.
- Linux.
- WebAssembly.

### Release process

Explain:

- How nightly builds work.
- How to retrieve nightly artifacts.
- How to create a versioned release.
- How to access release downloads.

### Platform limitations

Document:

- GPUI platform limitations.
- Browser compatibility.
- Linux runtime dependencies.
- Signing and notarisation requirements.
- Any platform-specific functionality.

## 13. Implementation sequence

Implement in the following order.

### Milestone 1: Minimal GPUI application

- Create the Cargo project.
- Integrate GPUI.
- Implement the basic application UI.
- Confirm it runs locally on the development operating system.

### Milestone 2: Desktop portability

- Build Windows.
- Build macOS ARM64.
- Build macOS Intel.
- Build Linux x64.
- Build Linux ARM64.

Resolve platform-specific compilation issues.

### Milestone 3: Browser support

- Implement the browser entry point.
- Configure the WASM target.
- Configure the browser build tool.
- Build the static application.
- Run it locally in a browser.
- Validate basic interactions.

### Milestone 4: CI pipeline

- Add GitHub Actions.
- Implement matrix builds.
- Add Cargo caching.
- Add formatting and linting.
- Add unit tests.
- Upload CI artifacts.

### Milestone 5: Nightly builds

- Add scheduled workflow.
- Package each target.
- Upload nightly artifacts.
- Include build metadata.

### Milestone 6: Versioned releases

- Implement tag-triggered releases.
- Generate checksums.
- Attach platform packages.
- Attach browser distribution.

### Milestone 7: Final validation

- Verify all download packages.
- Test desktop execution.
- Test browser execution.
- Document limitations.
- Update README.

## 14. Acceptance criteria

The project is complete when all of the following are true:

- [ ] A working GPUI application exists.
- [ ] Application logic and reusable UI are shared between platforms where supported.
- [ ] Windows x64 builds successfully.
- [ ] macOS ARM64 builds successfully.
- [ ] macOS Intel builds successfully.
- [ ] Linux x64 builds successfully.
- [ ] Linux ARM64 builds successfully.
- [ ] WebAssembly builds successfully.
- [ ] The WASM application runs in a browser page.
- [ ] Basic UI interactions work across desktop and browser.
- [ ] GitHub Actions builds all supported targets.
- [ ] Pull requests trigger validation builds.
- [ ] Pushes to main trigger builds.
- [ ] Nightly builds run automatically.
- [ ] Nightly artifacts are downloadable.
- [ ] Version tags trigger GitHub Releases.
- [ ] Release packages contain the necessary executable and assets.
- [ ] Build metadata is available in the application.
- [ ] README provides complete development and deployment instructions.

## 15. Engineering guidelines

The coding agent must:

1. Follow current GPUI documentation rather than relying on outdated examples.
2. Prefer simple, maintainable Rust code.
3. Avoid unnecessary dependencies.
4. Keep platform-specific code isolated.
5. Keep application logic independent of rendering and platform APIs wherever possible.
6. Use feature flags where they materially simplify platform-specific compilation.
7. Avoid hardcoding CI-specific paths.
8. Keep build workflows maintainable.
9. Pin third-party GitHub Actions to reviewed versions or commit SHAs.
10. Never commit signing credentials or secrets.
11. Add tests for meaningful application logic.
12. Document platform-specific workarounds.

If a proposed feature is unsupported by the current GPUI version, investigate alternatives and document the limitation rather than silently introducing a second UI framework.

## 16. Final deliverables

The coding agent should deliver:

1. Complete Rust source code.
2. Cargo configuration and lockfile.
3. Working desktop application.
4. Working WebAssembly application.
5. GitHub Actions workflows.
6. Automated nightly builds.
7. Automated versioned releases.
8. README and development documentation.
9. A summary of verified platform support.
10. A list of outstanding limitations or technical debt.

The priority is a small, reliable cross-platform proof of concept that establishes the architecture and automated distribution pipeline for future GPUI applications.