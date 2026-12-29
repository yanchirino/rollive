<!-- markdownlint-disable-next-line MD041 -->
<div align="center">

<img src=".github/assets/logo.png" alt="Rollive logo" width="96" height="96">

# Rollive

**Open-source desktop studio to record and live stream — scenes, sources, filters, multistreaming, a
unified chat and browser-based remote guests, built in Rust.**

[![CI](https://github.com/yanchirino/rollive/actions/workflows/ci.yml/badge.svg)](https://github.com/yanchirino/rollive/actions/workflows/ci.yml)
[![License: GPL-3.0-or-later](https://img.shields.io/badge/license-GPL--3.0--or--later-blue.svg)](LICENSE)
![Platforms](https://img.shields.io/badge/platforms-macOS%20%7C%20Windows%20%7C%20Linux-lightgrey)
![Status](https://img.shields.io/badge/status-in%20development-orange)
[![Good first issues](https://img.shields.io/github/issues/yanchirino/rollive/good%20first%20issue?label=good%20first%20issues)](https://github.com/yanchirino/rollive/labels/good%20first%20issue)

[![Rust](https://img.shields.io/badge/Rust-000000?style=for-the-badge&logo=rust&logoColor=white)](https://www.rust-lang.org)
[![TypeScript](https://img.shields.io/badge/TypeScript-3178C6?style=for-the-badge&logo=typescript&logoColor=white)](https://www.typescriptlang.org)
[![Svelte](https://img.shields.io/badge/Svelte-FF3E00?style=for-the-badge&logo=svelte&logoColor=white)](https://svelte.dev)
[![WGSL](https://img.shields.io/badge/WGSL-005A9C?style=for-the-badge&logo=webgpu&logoColor=white)](https://www.w3.org/TR/WGSL/)
[![CSS](https://img.shields.io/badge/CSS-663399?style=for-the-badge&logo=css&logoColor=white)](https://developer.mozilla.org/docs/Web/CSS)
[![Tauri](https://img.shields.io/badge/Tauri-24C8DB?style=for-the-badge&logo=tauri&logoColor=white)](https://tauri.app)
[![wgpu](https://img.shields.io/badge/wgpu-005A9C?style=for-the-badge&logo=webgpu&logoColor=white)](https://wgpu.rs)
[![FFmpeg](https://img.shields.io/badge/FFmpeg-007808?style=for-the-badge&logo=ffmpeg&logoColor=white)](https://ffmpeg.org)
[![WebRTC](https://img.shields.io/badge/WebRTC-333333?style=for-the-badge&logo=webrtc&logoColor=white)](https://webrtc.org)

[Download](#download) · [Platforms](#platforms) · [Features](#features) · [Status](#status) ·
[Build](#build-from-source) · [Architecture](#architecture) · [Contributing](#contributing) ·
[Community](#community)

<img src=".github/assets/studio.png" alt="Rollive studio: program, scenes, sources, mixer and chat"
  width="900">

<sub>Interface design — screenshots of the app will replace it with the first release.</sub>

</div>

## Download

| macOS (Apple Silicon)                                                                                                                                                                                        | Windows (x64)                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                         | Linux (x86_64)                                                                                                                                                                                                                                                                                                                                                                                                                                |
| ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| [![Download for macOS](https://img.shields.io/badge/macOS-Download-000000?style=for-the-badge&logo=apple&logoColor=white)](https://github.com/yanchirino/rollive/releases/latest/download/Rollive-macOS.dmg) | [![Download for Windows](https://img.shields.io/badge/Windows-Download-0078D4?style=for-the-badge&logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCI%2BPHBhdGggZmlsbD0id2hpdGUiIGQ9Ik0wIDBoMTEuMzc3djExLjM3Mkgwem0xMi42MjMgMEgyNHYxMS4zNzJIMTIuNjIzek0wIDEyLjYyM2gxMS4zNzdWMjRIMHptMTIuNjIzIDBIMjRWMjRIMTIuNjIzeiIvPjwvc3ZnPg%3D%3D&logoColor=white)](https://github.com/yanchirino/rollive/releases/latest/download/Rollive-Windows-setup.exe) | [![Download the AppImage](https://img.shields.io/badge/Linux-AppImage-FCC624?style=for-the-badge&logo=linux&logoColor=black)](https://github.com/yanchirino/rollive/releases/latest/download/Rollive-Linux.AppImage) [![Download the .deb](https://img.shields.io/badge/Debian%20%2F%20Ubuntu-.deb-A81D33?style=for-the-badge&logo=debian&logoColor=white)](https://github.com/yanchirino/rollive/releases/latest/download/Rollive-Linux.deb) |

Every build, with its release notes, is on the
[latest release](https://github.com/yanchirino/rollive/releases/latest) page. The app updates itself
once installed. Until the first release is published, [build from source](#build-from-source).

## Platforms

| Status      | Platforms                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                 |
| ----------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Supported   | [![YouTube](https://img.shields.io/badge/YouTube-FF0000?style=for-the-badge&logo=youtube&logoColor=white)](https://www.youtube.com) [![Twitch](https://img.shields.io/badge/Twitch-9146FF?style=for-the-badge&logo=twitch&logoColor=white)](https://www.twitch.tv) [![Kick](https://img.shields.io/badge/Kick-53FC18?style=for-the-badge&logo=kick&logoColor=black)](https://kick.com) and any RTMP/RTMPS, SRT or WHIP server                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                             |
| Coming soon | ![Instagram](https://img.shields.io/badge/Instagram-30363D?style=for-the-badge&logo=instagram&logoColor=8B949E) ![TikTok](https://img.shields.io/badge/TikTok-30363D?style=for-the-badge&logo=tiktok&logoColor=8B949E) ![Facebook](https://img.shields.io/badge/Facebook-30363D?style=for-the-badge&logo=facebook&logoColor=8B949E) ![X](https://img.shields.io/badge/X-30363D?style=for-the-badge&logo=x&logoColor=8B949E) ![LinkedIn](https://img.shields.io/badge/LinkedIn-30363D?style=for-the-badge&logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCI%2BPHBhdGggZmlsbD0id2hpdGUiIGQ9Ik0yMC40NDcgMjAuNDUyaC0zLjU1NHYtNS41NjljMC0xLjMyOC0uMDI3LTMuMDM3LTEuODUyLTMuMDM3LTEuODUzIDAtMi4xMzYgMS40NDUtMi4xMzYgMi45Mzl2NS42NjdIOS4zNTFWOWgzLjQxNHYxLjU2MWguMDQ2Yy40NzctLjkgMS42MzctMS44NSAzLjM3LTEuODUgMy42MDEgMCA0LjI2NyAyLjM3IDQuMjY3IDUuNDU1djYuMjg2ek01LjMzNyA3LjQzM2MtMS4xNDQgMC0yLjA2My0uOTI2LTIuMDYzLTIuMDY1IDAtMS4xMzguOTItMi4wNjMgMi4wNjMtMi4wNjMgMS4xNCAwIDIuMDY0LjkyNSAyLjA2NCAyLjA2MyAwIDEuMTM5LS45MjUgMi4wNjUtMi4wNjQgMi4wNjV6bTEuNzgyIDEzLjAxOUgzLjU1NVY5aDMuNTY0djExLjQ1MnpNMjIuMjI1IDBIMS43NzFDLjc5MiAwIDAgLjc3NCAwIDEuNzI5djIwLjU0MkMwIDIzLjIyNy43OTIgMjQgMS43NzEgMjRoMjAuNDUxQzIzLjIgMjQgMjQgMjMuMjI3IDI0IDIyLjI3MVYxLjcyOUMyNCAuNzc0IDIzLjIgMCAyMi4yMjIgMGguMDAzeiIvPjwvc3ZnPg%3D%3D&logoColor=8B949E) ![Vimeo](https://img.shields.io/badge/Vimeo-30363D?style=for-the-badge&logo=vimeo&logoColor=8B949E) ![Rumble](https://img.shields.io/badge/Rumble-30363D?style=for-the-badge&logo=rumble&logoColor=8B949E) |

A stream key alone is enough to go live. Signing in to YouTube, Twitch or Kick also sets the title
and category from Rollive and lets you write and moderate in the unified chat.

## Why Rollive

Rollive is a broadcasting and recording studio for streamers, podcasters, educators and anyone who
captures, composes, records or streams video from their computer. It is written from scratch in Rust
for low CPU, memory and latency, with a GPU compositor and hardware encoders, and adds what usually
needs extra tools: streaming to several platforms at once, one chat panel for all of them, remote
guests who join from a browser link, and isolated per-source recordings for editing.

## Features

| Area             | What you get                                                                                                                                                    |
| ---------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Scenes & sources | Screen, window and camera capture, images, text, colour, media files, nested scenes; move, scale, rotate, crop, bounding boxes, snapping and spacing guides     |
| Video filters    | Colour correction, chroma/colour/luma key, LUT, image mask, crop/pad, sharpen, scroll, render delay                                                             |
| Audio            | Per-source mixer with meters, monitoring, sync offset, six tracks; gain, noise gate, noise suppression (RNNoise), compressor, limiter, expander, 3-band EQ      |
| Recording        | Hardware encoders, crash-resistant files with automatic recovery, pause, split, chapters, replay buffer, isolated per-source (ISO) recordings and FCPXML export |
| Streaming        | RTMP/RTMPS, SRT and WHIP; multistream to Twitch, YouTube, Kick and custom servers with one encode per format and independent reconnection                       |
| Live production  | Studio mode (preview/program), a single-row transition bar, stingers, multiview, global hotkeys                                                                 |
| Vertical format  | A second 9:16 canvas per setup with its own scenes, recorded and streamed beside the main one with the same audio                                               |
| Unified chat     | Twitch, YouTube and Kick chat in one panel with replies and basic moderation; on-screen chat and featured-message sources                                       |
| Remote guests    | Guests join from a browser link over WebRTC — no install, no open ports (Cloudflare Tunnel) — with mix-minus and return feed                                    |
| Setups           | One saved setup per use case (scenes, audio, output, hotkeys) instead of separate profiles and collections                                                      |
| Integrations     | WebSocket remote-control API, WASM extensions, English and Spanish UI                                                                                           |

### Studio transitions

The transition bar keeps scene switching in one row: choose a transition, set its duration when it
uses one, fade to black, or take the preview to program. Open **Manage transitions…** from the
selector to add or edit transitions. New setups include **Move** and **Fade**, with **Fade**
selected; **Cut** remains available to add. A take duplicates the scene without copying its sources,
then swaps preview and program.

### Vertical format

Turn on **Vertical format** in a setup's options to add a 9:16 program beside the main one.

- **Own scenes:** the vertical canvas has its own scene list, and its sources are placed separately
  from the main ones.
- **Linked switching:** changing a scene on one canvas changes the matching one on the other, with
  the same transition on both. Turn the link off to switch them separately.
- **Broadcast format:** each destination streams 16:9 or 9:16. It starts at 16:9 and is locked while
  live.
- **Recording:** the vertical program is saved as a second file, with the same audio.
- **Projector:** any vertical scene opens fullscreen or in its own upright window.

![Studio mode with the 16:9 and 9:16 programs side by side, each with its own scenes](.github/assets/studio-vertical.png)

### Chat on screen

| On-screen chat                                                                                         | Featured message                                                                                      |
| ------------------------------------------------------------------------------------------------------ | ----------------------------------------------------------------------------------------------------- |
| ![Chat source showing Twitch, YouTube and Kick messages in the scene](.github/assets/overlay-chat.png) | ![Featured message source spotlighting one comment in the scene](.github/assets/overlay-featured.png) |

## Status

Rollive is **in active development** and has no stable release yet. macOS is the primary platform
today; Windows and Linux build and run in CI, with capture and encoder support still being
completed. Planned next: virtual camera, browser and slideshow sources, more transition types,
groups and blend modes. See the [open issues](https://github.com/yanchirino/rollive/issues).

## Build from source

### Prerequisites

| Tool                      | Version                       |
| ------------------------- | ----------------------------- |
| Rust                      | 1.100 or newer (edition 2024) |
| Node.js                   | 24                            |
| pnpm                      | 12.11.2 (`corepack enable`)   |
| FFmpeg (shared libraries) | 7.x                           |

- **macOS:** `brew install ffmpeg pkg-config`
- **Linux (Debian/Ubuntu):** the packages listed in [`ci.yml`](.github/workflows/ci.yml) (FFmpeg dev
  libraries, WebKitGTK 4.1, PipeWire, ALSA, clang).
- **Windows:** a shared FFmpeg 7 build with `FFMPEG_DIR` pointing at it.

### Run

```sh
git clone https://github.com/yanchirino/rollive.git
cd rollive
pnpm install
pnpm --dir apps/desktop tauri dev
```

### Check before a pull request

```sh
pnpm run lint       # rustfmt, clippy, eslint, stylelint, prettier, markdownlint, svelte-check
pnpm run coverage   # tests with coverage; Rust and frontend must stay at or above 85 %
pnpm run guardrails # project rules: exact versions, tests outside src, no any
```

## Architecture

```mermaid
flowchart LR
  C[rollive-capture<br/>screen · window · camera · audio] --> R[rollive-render<br/>wgpu compositor · filters · transitions]
  T[rollive-content<br/>image · text · media] --> R
  R --> O[rollive-output<br/>encoders · recording · streaming · replay]
  A[rollive-audio<br/>mixer · filters · meters] --> O
  G[rollive-guest<br/>WebRTC guests] --> R
  G --> A
  S[rollive-scene / rollive-setup<br/>model · persistence] --> R
  UI[apps/desktop<br/>Tauri 2 + Svelte 5] --> S
```

Rust + Tauri 2 + Svelte 5, a `wgpu` compositor with WGSL shaders, FFmpeg (libav) for encoding and
muxing. The preview is a native GPU surface: frames never cross the webview. Details, crate map and
conventions are in [ARCHITECTURE.md](ARCHITECTURE.md).

## Contributing

Contributions are welcome through pull requests from forks — start with
[CONTRIBUTING.md](CONTRIBUTING.md) and the
[good first issues](https://github.com/yanchirino/rollive/labels/good%20first%20issue). Areas where
help is most useful: Windows and Linux capture, encoders and testing on real hardware.

## Community

- [Discussions](https://github.com/yanchirino/rollive/discussions) for questions and ideas
- [Code of Conduct](CODE_OF_CONDUCT.md) · [Security policy](SECURITY.md) · [Support](SUPPORT.md)
- [Sponsor the project](https://github.com/sponsors/yanchirino)

## License

Rollive is free software under the [GNU General Public License v3.0 or later](LICENSE).
