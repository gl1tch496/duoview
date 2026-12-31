<p align="center">
  <img src="docs/media/hero.webp" alt="Duoview: your phone, now a second screen. A laptop shows the code to scan, and an iPhone shows the computer's screen." width="100%">
</p>

<p align="center">
  <b>English</b> · <a href="README.ar.md">العربية</a>
</p>

<p align="center">
  <a href="#connect-a-phone">Connect</a> ·
  <a href="#what-the-phone-can-do">Features</a> ·
  <a href="#set-up">Set up</a> ·
  <a href="docs/architecture.md">Architecture</a> ·
  <a href="docs/roadmap.md">Roadmap</a> ·
  <a href="#license">MIT License</a>
</p>

Duoview is an open source desktop app that turns an iPhone or Android phone into a second screen for your computer. It is meant for small windows such as chat, music, timers, notes and stream controls. There is no phone app to install, and everything stays on your own network.

> [!NOTE]
> **Early development.** It runs on Windows and has only been tested with emulated phones so far. An extra screen needs a separate display driver. See the [roadmap](docs/roadmap.md).

<p align="center">
  <img src="docs/media/reel.gif" alt="A tour of Duoview: connecting a phone, controlling the computer, and switching between English and Arabic." width="100%">
</p>
<p align="center"><a href="docs/media/reel.mp4">Watch it in full quality</a></p>

## Connect a phone

<p align="center">
  <img src="docs/media/scan.gif" alt="An iPhone scans the code on the computer, the computer allows it, and the screen shows up on the phone." width="100%">
</p>

1. Connect the phone and the computer to the same Wi-Fi.
2. In Duoview, choose **Connect a phone**. If Windows Firewall asks, allow Duoview on the type of network you use.
3. Scan the code with the iPhone or Android camera and open the link.
4. Choose **Allow** on the computer.

## What the phone can do

<p align="center">
  <img src="docs/media/iphone-17.webp" alt="Three iPhone 17 screens: the keyboard, the shortcuts, and the media keys with the trackpad." width="100%">
</p>

| | |
| --- | --- |
| **Touch** | Tap to click, drag to drag, hold to right-click, and scroll with two fingers |
| **Trackpad** | Slide to move the mouse, tap to click, tap then slide to drag |
| **Keyboard** | Type into any app, with accents, emoji and autocorrect |
| **Shortcuts** | 27 buttons, such as copy, paste, switch app, screenshot and task manager |
| **Media** | Play, pause, skip and change the volume |
| **Lock** | Lock the computer. Unlocking still needs your password or PIN there |
| **Menu** | Full screen, fill the phone's screen, choose another screen, disconnect |

iPhone and Android open the same page and get the same controls:

<p align="center">
  <img src="docs/media/phones.webp" alt="An iPhone waits to be allowed, an iPhone shows the computer's screen, and an Android phone shows the keyboard." width="100%">
</p>

You decide what a phone may do on the **Control** page in Duoview. Safari on iPhone can only show a video in full screen, so there it is only for watching. Windows does not let Duoview control apps that run as administrator.

## The app

<p align="center">
  <img src="docs/media/app.webp" alt="The Connect, Control, Displays and Devices pages of Duoview." width="100%">
</p>

## English and Arabic

<p align="center">
  <img src="docs/media/arabic.webp" alt="Duoview in Arabic on a laptop and an iPhone, laid out from right to left." width="100%">
</p>

Choose the language in **Settings**. In Arabic the whole window turns around and reads from right to left. The phone's page follows the next time you scan.

## How it works

<p align="center">
  <img src="docs/media/how-it-works.webp" alt="Five steps: capture, encode, stream, show and control." width="100%">
</p>

[Architecture](docs/architecture.md) explains each step, and [Security](SECURITY.md) explains how a connection is protected.

## Use the phone as an extra screen

Windows only adds a screen without a monitor when a virtual display driver is installed. Duoview does not include or install one. It has been tried with [Virtual Display Driver](https://github.com/VirtualDrivers/Virtual-Display-Driver) 26.12.3, a separate open source project with its own risks and instructions.

1. Install the driver. This needs administrator rights.
2. Press **Windows + P** and choose **Extend**.
3. In Duoview, open **Displays** and choose the new screen.

Then drag windows past the edge of your main screen to see them on the phone.

## Built with

<p align="center">
  <a href="https://www.rust-lang.org"><img src="docs/media/stack/rust.svg" width="64" height="64" alt="Rust" title="Rust"></a>
  <a href="https://v2.tauri.app"><img src="docs/media/stack/tauri.svg" width="64" height="64" alt="Tauri 2" title="Tauri 2"></a>
  <a href="https://nextjs.org"><img src="docs/media/stack/nextjs.svg" width="64" height="64" alt="Next.js 16" title="Next.js 16"></a>
  <a href="https://react.dev"><img src="docs/media/stack/react.svg" width="64" height="64" alt="React 19" title="React 19"></a>
  <a href="https://www.typescriptlang.org"><img src="docs/media/stack/typescript.svg" width="64" height="64" alt="TypeScript" title="TypeScript"></a>
  <a href="https://tailwindcss.com"><img src="docs/media/stack/tailwindcss.svg" width="64" height="64" alt="Tailwind CSS 4" title="Tailwind CSS 4"></a>
  <a href="https://webrtc.org"><img src="docs/media/stack/webrtc.svg" width="64" height="64" alt="WebRTC" title="WebRTC"></a>
  <a href="https://pnpm.io"><img src="docs/media/stack/pnpm.svg" width="64" height="64" alt="pnpm" title="pnpm"></a>
</p>

## Set up

You need:

- [Node.js](https://nodejs.org) 20.9 or newer
- [pnpm](https://pnpm.io/installation)
- [Rust](https://rustup.rs) stable, 1.92 or newer
- The [Tauri prerequisites](https://v2.tauri.app/start/prerequisites/) for your system. On Windows these are the Microsoft C++ Build Tools and WebView2, which Windows 10 and 11 normally include.

Then run:

```sh
git clone https://github.com/gl1tch496/duoview.git
cd duoview
pnpm install
pnpm tauri dev
```

### Scripts

| Command | What it does |
| --- | --- |
| `pnpm tauri dev` | Runs the desktop app with live reload |
| `pnpm tauri build` | Builds the desktop app and its installers |
| `pnpm dev` | Runs only the interface, at `http://localhost:3000` |
| `pnpm build` | Exports the interface to `out/` |
| `pnpm lint` | Runs ESLint |
| `pnpm typecheck` | Checks the TypeScript types |

Run the Rust checks inside `src-tauri/`: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo check` and `cargo test`. They need the `out/` folder, so run `pnpm build` once first.

### Structure

```text
src/            Interface: Next.js, exported as static files
  app/          Pages, fonts and globals.css, which holds every design value
  components/   Layout, UI and icon components
  config/       Navigation and names
  hooks/        Sidebar, language, connection, settings and screens
  i18n/         Every text, in English and Arabic
  lib/          Class names, motion values and calls to Rust
  types/        Types shared with Rust
src-tauri/      Desktop app: Rust and Tauri
scripts/        Build step for a Next.js bug on Windows
viewer/         The page that opens in the phone's browser
docs/           Architecture, platform support, roadmap and pictures
```

## More

| | |
| --- | --- |
| [Architecture](docs/architecture.md) | The parts, and the way from screen to phone |
| [Platform support](docs/platform-support.md) | What runs where |
| [Roadmap](docs/roadmap.md) | What works and what comes next |
| [Contributing](CONTRIBUTING.md) | How to help. Please read it first |
| [Security](SECURITY.md) | Protections, limits and reporting a problem |
| [Code of Conduct](CODE_OF_CONDUCT.md) | How we treat each other |

## License

Duoview is free to use, change and share under the [MIT License](LICENSE). Some parts have their own terms:

- **Icons** in the app are by [Iconsax](https://iconsax.io), used through the [`iconsax-reactjs`](https://www.npmjs.com/package/iconsax-reactjs) package. The package is MIT licensed. Iconsax's [usage rules](https://docs.iconsax.io/license-and-terms/license) also apply to the artwork, and they do not allow sharing the icons as loose files or packs. Do not add Iconsax SVG files to this repository.
- **Figtree** and **Readex Pro**, the typefaces, are under the SIL Open Font License: [Figtree](src/app/fonts/OFL-figtree.txt), [Readex Pro](src/app/fonts/OFL-readex-pro.txt).
- **Technology icons** above are from [Simple Icons](https://simpleicons.org) (CC0), recolored. The logos belong to their owners.

The pictures show the real interface with example content. The phones and the laptop are drawn mockups. iPhone is a trademark of Apple Inc., and Android is a trademark of Google LLC. Duoview is not connected to either company.

<br>

<p align="center">
  <img src="docs/media/footer.svg" alt="Duoview: your phone, now a second screen" width="100%">
</p>

<p align="center">
  <a href="#top">Back to top</a> ·
  <a href="https://github.com/gl1tch496/duoview/issues">Report a problem</a> ·
  <a href="LICENSE">MIT License</a>
</p>
