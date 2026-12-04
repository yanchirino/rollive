# Architecture

How Rollive is put together: the processes, the crates, how a frame travels from a capture to a file
or a stream, and the conventions every change follows.

## Overview

```mermaid
flowchart LR
  subgraph Inputs
    C[rollive-capture]
    T[rollive-content]
    G[rollive-guest]
  end
  subgraph Core
    S[rollive-scene + rollive-setup]
    R[rollive-render]
    A[rollive-audio]
  end
  subgraph Outputs
    O[rollive-output]
  end
  UI[apps/desktop: Svelte UI] -- Tauri commands --> APP[apps/desktop/src-tauri]
  APP -- events --> UI
  APP --> S
  C -- video frames --> R
  T -- frames --> R
  G -- video --> R
  C -- audio --> A
  G -- audio --> A
  S -- scene model --> R
  R -- composed canvas --> O
  A -- mixed tracks --> O
  R -- native GPU surface --> W[window preview]
```

- **One desktop process** (Tauri 2). The Svelte webview is only the interface; media never passes
  through it.
- **The preview is a native `wgpu` surface** drawn under the webview. The UI tells the Rust side
  where to paint (layers), and frames never cross IPC.
- **Real-time work runs on dedicated threads** with lock-free hand-offs (latest-frame slots,
  channels). Async (`tokio`) is used for network and I/O only, never on the media hot path.
- **The guest page** (`apps/guest-web`) is a separate Svelte app served to remote guests; it talks
  to the studio over WebRTC and a WebSocket signalling server.

## Repository layout

```text
apps/
  desktop/            Svelte 5 UI (src/) and the Tauri shell (src-tauri/)
    src/features/<feature>/   one folder per feature: components, stores, logic
    src/shared/               UI kit, i18n, IPC helpers, generated bindings
    tests/                    frontend tests, mirroring src/features
  guest-web/          browser page for remote guests
  crates/rollive-*/   Rust libraries, one responsibility each, tests in tests/
```

## Crates

| Crate                    | Responsibility                                                                        |
| ------------------------ | ------------------------------------------------------------------------------------- |
| `apps/desktop/src-tauri` | App shell: Tauri commands and events, state, wiring between crates                    |
| `rollive-setup`          | Versioned setup files (`.rollive`), chained migrations, app preferences               |
| `rollive-scene`          | Scenes, items, sources, transforms, filters and edit history                          |
| `rollive-render`         | `wgpu` compositor, WGSL filters and transitions, output scaling and colour conversion |
| `rollive-capture`        | Screen, window, camera and audio device capture per OS                                |
| `rollive-content`        | Content sources: image, text, media files                                             |
| `rollive-media`          | Shared frame types and pixel conversions                                              |
| `rollive-audio`          | Audio mixing, filters and meters                                                      |
| `rollive-output`         | Encoders, recording, streaming, replay buffer, virtual camera                         |
| `rollive-realtime`       | Real-time thread priority and the latency-critical activity per OS                    |
| `rollive-chat`           | Platform chat clients                                                                 |
| `rollive-auth`           | OAuth sign-in with the system browser and a loopback redirect                         |
| `rollive-http`           | Local HTTP and WebSocket server bootstrap shared by guests and the remote API         |
| `rollive-guest`          | WebRTC guests and signalling                                                          |
| `rollive-remote`         | WebSocket remote-control API                                                          |
| `rollive-ext`            | WASM extensions and scripting                                                         |

Dependencies point inward: capture, content, audio and output never depend on the app shell, and the
scene model depends on nothing but `serde`.

## A frame's journey

1. A capture or content source writes its newest frame into a slot; older frames are dropped.
2. The render thread composes the program (and the preview in studio mode) from the scene model:
   each item's transform, crop, bounds and filter chain, then the active transition.
3. The composed canvas is shown on the native preview surface and, when an output is active, scaled
   and converted for the encoder.
4. `rollive-output` encodes once (hardware encoders through FFmpeg/libav) and fans the packets out
   to the recording, every streaming destination and the replay buffer.
5. Audio follows the same path: per-source capture → filters → mixer tracks → AAC encode → muxers.

## Interface ↔ core

- Every Tauri command and event name is a constant (`apps/desktop/src/shared/ipc/Command.ts` and the
  matching Rust constants). Payload types are generated from Rust with `ts-rs` into
  `apps/desktop/src/shared/bindings` (`pnpm run bindings`); never edit them by hand.
- Scene edits go through one typed `SceneCommand` enum, so undo, persistence and the remote API
  share the same path.

## Persistence

- A **setup** (`<name>.rollive`, versioned JSON) holds everything for one use case: scenes, sources,
  audio, video, recording, streaming and hotkeys. App preferences (language, theme, accessibility)
  live apart.
- Format changes add one step to the migration chain in `rollive-setup`; old setups always load.
- Secrets (stream keys, OAuth tokens) live in the OS keychain and never cross IPC.

## Conventions

- **Feature per module, one concept per file**, named after the concept.
- **Everything typed**: enums for states and variants, structs/interfaces for data, schemas at every
  boundary; no `any`, no magic strings — identifiers, routes, i18n keys and repeated values are
  constants or literal types.
- **DRY, SRP, YAGNI**: knowledge lives in one place; no speculative abstractions.
- **Exact dependency versions** (`=x.y.z` in Cargo, `save-exact` in pnpm).
- **Tests outside the sources**: each crate's `tests/`, and `apps/desktop/tests/` for the UI.
  Coverage stays at or above 85 % for Rust and the frontend.
- **Styling only through design tokens** (`apps/desktop/src/shared/ui/tokens.css`).
- **Lines up to 100 characters**; comments only for a non-obvious why.
- **No automatic quality limits**: nothing is cropped, downscaled or throttled by code; every
  quality setting belongs to the user.

## Tooling

| Command                             | What it does                                                                                    |
| ----------------------------------- | ----------------------------------------------------------------------------------------------- |
| `pnpm install`                      | Installs the frontend workspace                                                                 |
| `pnpm --dir apps/desktop tauri dev` | Runs the app in development                                                                     |
| `pnpm run lint`                     | rustfmt, clippy (`-D warnings`), taplo, eslint, stylelint, prettier, markdownlint, svelte-check |
| `pnpm run test`                     | Rust and frontend tests                                                                         |
| `pnpm run coverage`                 | Tests with coverage gates (85 %)                                                                |
| `pnpm run bindings`                 | Regenerates TypeScript types from Rust                                                          |
