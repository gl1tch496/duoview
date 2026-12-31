<p align="center">
  <img src="../docs/media/banners/architecture.webp" alt="Architecture: from your screen to your phone" width="100%">
</p>

<p align="center">
  <a href="../README.md">Duoview</a> ·
  <a href="../docs/architecture.md">Architecture</a> ·
  <a href="../docs/platform-support.md">Platform support</a> ·
  <a href="../docs/roadmap.md">Roadmap</a> ·
  <a href="../CONTRIBUTING.md">Contributing</a> ·
  <a href="../SECURITY.md">Security</a>
</p>

# Architecture

## Parts

- **Interface** (`src/`): a Next.js app exported as static files and shown in a Tauri window.
- **Desktop backend** (`src-tauri/`): Rust code that does all the screen, video and input work.
- **Viewer** (`viewer/`): a page for the phone's browser. iPhone and Android use the same page.

## From screen to phone

<p align="center">
  <img src="media/how-it-works.webp" alt="Five steps: capture, encode, stream, show and control." width="100%">
</p>

| Step | What happens | Owner |
| --- | --- | --- |
| 1 | Find the screens. Creating a virtual one is not built yet | `src-tauri/src/display/` |
| 2 | Pair with a phone | `src-tauri/src/devices/` |
| 3 | Capture the chosen screen | `src-tauri/src/capture/` |
| 4 | Encode the frames as H.264 on the graphics card | `src-tauri/src/encode/` |
| 5 | Stream the video over local Wi-Fi with WebRTC | `src-tauri/src/stream/` |
| 6 | Show the video, and send touches back | `viewer/` |
| 7 | Turn touches and typing into mouse and keyboard input | `src-tauri/src/input/` |

Captured frames stay on the graphics card until they are encoded. If its encoder does not work, the one that is part of Windows takes over.

## Pairing

1. The app starts a small web server on its local network address and shows a QR code with a random secret.
2. The phone opens the page and sends the secret with a WebRTC offer.
3. The user allows or refuses the phone on the computer.
4. Once the phone is connected, the web server stops.

One phone can be connected at a time. To connect again, scan a new code. [SECURITY.md](../SECURITY.md) lists the protections and their limits.

## State

`src-tauri/src/state.rs` holds the connection status and sends every change to the interface, which never guesses it. Settings are saved in `settings.json` in the app's configuration folder. A running stream follows them at once.

## Languages

The app is in English and Arabic. Its texts are in `src/i18n/`, and the choice is one of the settings, so Rust knows it too. The interface keeps a copy in the browser's storage, which lets the window open in the right language and direction before Rust answers.

Errors come from Rust as a code with an English message, and `src/i18n/ar.ts` translates them by that code. `pairing.rs` serves the phone's page in the language of the app.

## Virtual monitors on Windows

Windows needs a display driver to add a virtual monitor. Duoview neither contains nor installs one. A virtual monitor shows up in the list of screens like any other, so capture and touch need no special code. This was tried with [Virtual Display Driver](https://github.com/VirtualDrivers/Virtual-Display-Driver) 26.12.3. Its control pipe accepts commands from every program on the computer, which matters before Duoview relies on it.

## System-specific code

Windows code lives in files named `windows.rs` or `windows_*.rs`, compiled only on Windows. Another desktop system would add its own file beside them.

## Interface and Rust

The interface calls Rust through `src/lib/tauri.ts`. Tauri blocks every command that `src-tauri/capabilities/default.json` does not allow. These types must match:

| TypeScript | Rust |
| --- | --- |
| `src/types/app.ts` | `commands/app.rs`, `display/mod.rs`, `error.rs` and `settings.rs` |
| `src/types/device.ts` | `devices/` and `state.rs` |

<br>

<p align="center">
  <img src="../docs/media/footer.svg" alt="Duoview: your phone, now a second screen" width="100%">
</p>

<p align="center">
  <a href="../README.md">Back to Duoview</a> ·
  <a href="https://github.com/gl1tch496/duoview/issues">Report a problem</a> ·
  <a href="../LICENSE">MIT License</a>
</p>
