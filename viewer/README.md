<p align="center">
  <img src="../docs/media/banners/viewer.webp" alt="The phone's page: plain HTML, CSS and JavaScript" width="100%">
</p>

<p align="center">
  <a href="../README.md">Duoview</a> ·
  <a href="../docs/architecture.md">Architecture</a> ·
  <a href="../docs/platform-support.md">Platform support</a> ·
  <a href="../docs/roadmap.md">Roadmap</a> ·
  <a href="../CONTRIBUTING.md">Contributing</a> ·
  <a href="../SECURITY.md">Security</a>
</p>

# Viewer

The page that opens in the phone's browser after someone scans the code. It shows the video from the computer and sends touches back, on iPhone and Android alike.

It is plain HTML, CSS and JavaScript with no build step. The desktop app includes the files when it is compiled, and `src-tauri/src/devices/pairing.rs` serves them.

| On the phone | On the computer |
| --- | --- |
| Tap | Click |
| Drag | Drag with the left button |
| Hold | Right-click |
| Move two fingers | Scroll |

`controls.js` adds the **Control** panel, with a trackpad, a keyboard, shortcuts, media keys and a lock button. It only offers what the computer allows.

`arabic.js` holds the Arabic texts. The computer serves the page in the language of the app.

<br>

<p align="center">
  <img src="../docs/media/footer.svg" alt="Duoview: your phone, now a second screen" width="100%">
</p>

<p align="center">
  <a href="../README.md">Back to Duoview</a> ·
  <a href="https://github.com/gl1tch496/duoview/issues">Report a problem</a> ·
  <a href="../LICENSE">MIT License</a>
</p>
