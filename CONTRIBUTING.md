<p align="center">
  <img src="docs/media/banners/contributing.webp" alt="Contributing: small steps, clear code, equal phones" width="100%">
</p>

<p align="center">
  <a href="README.md">Duoview</a> ·
  <a href="docs/architecture.md">Architecture</a> ·
  <a href="docs/platform-support.md">Platform support</a> ·
  <a href="docs/roadmap.md">Roadmap</a> ·
  <a href="CONTRIBUTING.md">Contributing</a> ·
  <a href="SECURITY.md">Security</a>
</p>

# Contributing to Duoview

Thank you for helping. Duoview is in early development, so please open an issue before you start a large change.

By taking part you agree to the [Code of Conduct](CODE_OF_CONDUCT.md).

## Before you open a pull request

Follow the setup in the [README](README.md), then run the same checks as CI:

```sh
pnpm lint
pnpm typecheck
pnpm build
cd src-tauri
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo check
cargo test
```

If you change capture or encoding, also run `cargo test -- --ignored`. It uses your real screen and graphics card.

## Rules for the code

- **Phones:** treat iPhone and Android equally in code, text and docs.
- **Colors:** define them in `src/app/globals.css`. Components use the names only.
- **Texts:** put every text in both `src/i18n/en.ts` and `src/i18n/ar.ts`. The phone's page has its Arabic in `viewer/arabic.js`.
- **Direction:** Arabic reads from right to left. Use `ms-`, `me-`, `ps-`, `pe-`, `start-` and `end-` instead of left and right.
- **Motion:** define durations, easings and springs in `src/lib/motion.ts`. Support reduced motion.
- **Icons:** use Iconsax through the `<Icon>` component, and export new icons from `src/components/icons/index.ts`. Do not copy SVG files into the repository.
- **Desktop systems:** keep system-specific Rust code in its own file, such as `windows.rs`, behind a `#[cfg(target_os = "...")]`.
- **Pictures:** screenshots in `docs/media/` use example content. Never show a real desktop, address or code.
- **Permissions:** every new Tauri command must be listed in `src-tauri/build.rs` and allowed in `src-tauri/capabilities/`.
- **Offline:** the app must work without internet access. Do not load anything from a CDN.
- **Dependencies:** ask in an issue before adding one.

<br>

<p align="center">
  <img src="docs/media/footer.svg" alt="Duoview: your phone, now a second screen" width="100%">
</p>

<p align="center">
  <a href="README.md">Back to Duoview</a> ·
  <a href="https://github.com/gl1tch496/duoview/issues">Report a problem</a> ·
  <a href="LICENSE">MIT License</a>
</p>
