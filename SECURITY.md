<p align="center">
  <img src="docs/media/banners/security.webp" alt="Security: only the phone you allow gets in" width="100%">
</p>

<p align="center">
  <a href="README.md">Duoview</a> ·
  <a href="docs/architecture.md">Architecture</a> ·
  <a href="docs/platform-support.md">Platform support</a> ·
  <a href="docs/roadmap.md">Roadmap</a> ·
  <a href="CONTRIBUTING.md">Contributing</a> ·
  <a href="SECURITY.md">Security</a>
</p>

# Security

Duoview is in early development and has no released version. Only the latest code on the main branch receives fixes.

## How a connection is protected

- Duoview only opens a port while it shows a code or a phone is connecting, and only on the local network.
- A phone needs the secret from the code, and someone must allow it on the computer.
- The **Control** page decides whether the phone can use the mouse, type, control media and lock the computer. The computer checks this for every message. Turning off touch control also stops the phone from switching screens.
- A phone that can type can do almost anything you can, so only allow your own.
- Video, touches and typing are encrypted by WebRTC.
- **Known limit:** the phone loads its page over plain HTTP, because a computer on a home network has no trusted certificate. Someone who can change traffic on your Wi-Fi while you pair could take over the connection. Only pair on a network you trust.

## Report a problem

Please do not open a public issue. Use **Report a vulnerability** in the **Security** tab of the GitHub repository, which sends a private report to the maintainers.

Include what you found, how to reproduce it and what an attacker could do with it.

<br>

<p align="center">
  <img src="docs/media/footer.svg" alt="Duoview: your phone, now a second screen" width="100%">
</p>

<p align="center">
  <a href="README.md">Back to Duoview</a> ·
  <a href="https://github.com/gl1tch496/duoview/issues">Report a problem</a> ·
  <a href="LICENSE">MIT License</a>
</p>
