---
name: Athena Phase 1 MVP
overview: "Implement Athena’s Phase 1 MVP on the existing Phase 0 scaffold: tray + three windows, persisted settings, WASAPI loopback FFT at ~60 Hz over a binary Tauri Channel, dark-glass player/overlay/screensaver UIs, and stub media/lyrics provider interfaces."
todos:
  - id: deps-crate-layout
    content: Update Cargo.toml (tray, single-instance, cpal/FFT crates), remove greet, add Rust module tree and lib.rs wiring
    status: completed
  - id: windows-tray-caps
    content: Create overlay/screensaver windows, tray menu, hide-to-tray, single-instance, split capabilities
    status: completed
  - id: settings
    content: Persist settings.json in app data; get_settings/set_settings + settings-changed event
    status: completed
  - id: audio-engine
    content: WASAPI loopback capture, rtrb, 2048 FFT bands/beat, 60 Hz raw Channel publisher, audio commands
    status: completed
  - id: frontend-ui
    content: audioFrame decoder, useAudioFrame hook, player/overlay/screensaver UIs, transparent overlay / black screensaver CSS
    status: completed
  - id: stubs-verify
    content: Stub MediaProvider/LyricsProvider + TS contracts; npm run build and cargo check
    status: completed
isProject: false
---

# Athena Phase 1 MVP

Phase 0 is already in place at [`g:\Work\Athena`](g:\Work\Athena). Phase 1 fills in the Rust domain modules, per-window capabilities, and the three frontend apps. Overlay and screensaver stay on their own Vite entries so they do not pull in the player bundle.

## Architecture

```mermaid
flowchart LR
  Tray[SystemTray] --> MainWin[main]
  Tray --> OverlayWin[overlay]
  Tray --> SaverWin[screensaver]
  Wasapi[WASAPICallback] --> Ring[rtrbSPSC]
  Ring --> Fft[AnalysisThread]
  Fft --> Ch[ChannelRawBytes]
  Ch --> MainWin
  Ch --> OverlayWin
  Ch --> SaverWin
  Settings[settings.json] --> MainWin
  Settings --> OverlayWin
  Settings --> SaverWin
```

**Transport rule:** audio frames go only through `Channel<InvokeResponseBody>` + `InvokeResponseBody::Raw(...)`. Do **not** use `Channel<Vec<u8>>` (that JSON-encodes a number array) and do **not** `emit` JSON for the 60 Hz path. Infrequent status/settings may still use events.

**cpal 0.18.2 gotchas:** `build_input_stream` takes `StreamConfig` by value; streams start paused so call `play()`; WASAPI loopback is `default_output_device()` + `default_output_config()` + `build_input_stream(...)`.

---

## 1. Dependencies and crate layout

Update [`src-tauri/Cargo.toml`](src-tauri/Cargo.toml):

- `tauri = { version = "2", features = ["tray-icon", "image-png"] }`
- Add `tauri-plugin-single-instance = "2"` (register **first** in `lib.rs`)
- Add `cpal = "0.18.2"`, `rustfft`, `realfft`, `rtrb`, `parking_lot`, `thiserror`
- Keep `serde` / `serde_json` / `tauri-plugin-opener` (opener stays on **main** only; unused in UI)
- Remove the template `greet` command from [`src-tauri/src/lib.rs`](src-tauri/src/lib.rs)

New Rust tree:

- [`src-tauri/src/lib.rs`](src-tauri/src/lib.rs) — builder, plugins, state, `generate_handler!`
- [`src-tauri/src/commands.rs`](src-tauri/src/commands.rs) — thin IPC wrappers
- [`src-tauri/src/windows/`](src-tauri/src/windows/) — `mod.rs`, overlay/screensaver builders, tray, hide-on-close
- [`src-tauri/src/settings/mod.rs`](src-tauri/src/settings/mod.rs)
- [`src-tauri/src/audio/`](src-tauri/src/audio/) — `mod.rs`, `capture.rs`, `fft.rs`, `bands.rs`, `beat.rs`, `publisher.rs`
- [`src-tauri/src/media/mod.rs`](src-tauri/src/media/mod.rs) and [`src-tauri/src/lyrics/mod.rs`](src-tauri/src/lyrics/mod.rs) — traits + `Null*` only

---

## 2. Windows, tray, capabilities

**`main` stays in** [`src-tauri/tauri.conf.json`](src-tauri/tauri.conf.json) (already 380×520, undecorated, transparent, `noRedirectionBitmap`). Add a custom drag region in the player UI (`data-tauri-drag-region`). On `CloseRequested`, `prevent_close()` + `hide()` so the app lives in the tray.

**Create `overlay` and `screensaver` in Rust `setup`**, not in `tauri.conf.json`, so overlay can be sized to the primary monitor immediately:

- **overlay** (`overlay.html`): transparent, frameless, no shadow, always-on-top, `skip_taskbar(true)`, `focused(false)`, `focusable(false)`, `no_redirection_bitmap(true)`, sized/positioned to `primary_monitor()`, then `set_ignore_cursor_events(true)`. Visible on launch iff `overlay_enabled && start_overlay_on_launch`.
- **screensaver** (`screensaver.html`): fullscreen, frameless, always-on-top, starts **hidden**. Frontend hides it on `Esc` or mouse move after ~1 s grace via `close_screensaver`.

**Tray** via `TrayIconBuilder` + `app.default_window_icon()`:

- Show Athena — show + focus `main`
- Toggle Overlay — `set_overlay_enabled`
- Open Screensaver — `open_screensaver`
- Quit — `app.exit(0)`

**Single instance:** `tauri_plugin_single_instance::init(...)` as the **first** plugin; second launch shows/focuses `main`.

Replace [`src-tauri/capabilities/default.json`](src-tauri/capabilities/default.json) with three files:

- [`src-tauri/capabilities/main.json`](src-tauri/capabilities/main.json) — `windows: ["main"]`; `core:default`, `core:window` hide/show/minimize/start-dragging, `core:event` listen, `opener:default`, plus app command allows (`allow-get-settings`, `allow-set-settings`, `allow-audio-status`, `allow-subscribe-audio-frames`, `allow-set-overlay-enabled`, `allow-open-screensaver`, `allow-close-screensaver`)
- [`src-tauri/capabilities/overlay.json`](src-tauri/capabilities/overlay.json) — `get_settings`, `subscribe_audio_frames`, `core:event:allow-listen` only
- [`src-tauri/capabilities/screensaver.json`](src-tauri/capabilities/screensaver.json) — overlay set plus `close_screensaver`

Overlay/screensaver must **not** get window-create or click-through-off permissions.

---

## 3. Settings persistence

JSON file at `app.path().app_data_dir()/settings.json` (Windows: `%APPDATA%\com.dragonzemp.athena\settings.json`).

```rust
struct Settings {
  overlay_enabled: bool,          // default true
  glow_intensity: f32,            // 0.0–1.0, default 0.75
  glow_color: String,             // "#22d3ee"
  clock_24h: bool,                // default true
  start_overlay_on_launch: bool,  // default true
}
```

Commands: `get_settings`, `set_settings` (merge + atomic write). After a successful set, `emit("settings-changed", settings)` so overlay/screensaver update color/intensity without polling. Audio frames stay off this path.

---

## 4. WASAPI loopback + FFT + Channel

**Capture** ([`audio/capture.rs`](src-tauri/src/audio/capture.rs)):

- Host default output device + `default_output_config()`
- Match `f32` / `i16` / `i32`; downmix to mono `f32` in the callback
- Push into `rtrb` SPSC (~16k–32k capacity). No alloc growth, no locks, no Tauri on the callback
- On stream error / `DeviceChanged`: set status, retry default device off the audio thread
- Expose `audio_status`: `{ capturing, device_name, sample_rate, error }`

**Analysis thread** (hop ≈ `sample_rate / 60`, FFT 2048, precomputed Hann, reused `realfft` buffers):

- Bands: bass 20–150 Hz, mid 150–2000 Hz, treble 2000–8000 Hz, plus slow AGC
- Beat: spectral flux on bass bins, adaptive threshold, ~200 ms refractory
- 16 log-spaced `u8` spectrum bars (20 Hz–8 kHz)

**Packed little-endian frame (48 bytes):**

- `u32 seq`
- `f32 bass, mid, treble, beat, rms`
- `u8 spectrum[16]`
- `u8 capturing`, `u8 beat_flag`, `u8[2] pad`

**Publisher:** after each hop, `channel.send(InvokeResponseBody::Raw(frame.to_vec()))` only for subscribers whose window `is_visible()`. `subscribe_audio_frames(window, on_frame: Channel)` stores `(label, channel)` in `parking_lot` state; drop dead channels on send error.

Other commands: `set_overlay_enabled` (show/hide overlay + persist), `open_screensaver`, `close_screensaver`.

---

## 5. Frontend

Keep three entries; move UI into window folders so overlay/screensaver stay small.

- [`src/lib/audioFrame.ts`](src/lib/audioFrame.ts) — decode 48-byte `ArrayBuffer` (handle `ArrayBuffer` | `Uint8Array`)
- [`src/hooks/useAudioFrame.ts`](src/hooks/useAudioFrame.ts) — `Channel` + `invoke("subscribe_audio_frames")`; latest frame in a **ref** for rAF; throttle React state (~10 Hz) for numeric labels
- [`src/lib/ipc.ts`](src/lib/ipc.ts) — typed `invoke` wrappers
- [`src/types/audio.ts`](src/types/audio.ts), [`src/types/media.ts`](src/types/media.ts), [`src/types/lyrics.ts`](src/types/lyrics.ts)

**Player** [`src/windows/player/`](src/windows/player/) — replace placeholder [`src/App.tsx`](src/App.tsx):

- Custom titlebar (drag region, minimize, close-to-tray)
- Capture status + device name
- Live bass/mid/treble/beat meters + 16-bar spectrum
- Overlay toggle, Open Screensaver
- In-window settings popover: glow intensity slider, color picker, 12/24h clock

**Overlay** [`src/windows/overlay/`](src/windows/overlay/): four-edge neon glow (CSS gradients / box-shadow), pulse from `bass + beat`, color/intensity from settings. CSS: `html, body { background: transparent; }` — keep `body[data-athena-window="overlay"]` transparent; **remove screensaver from that transparent rule**.

**Screensaver** [`src/windows/screensaver/`](src/windows/screensaver/): **pure black** background, subtle edge glow, top date + digital clock (`clock_24h`), centered placeholder lyric with fade/translate on beat. Esc or mouse-move after grace → `close_screensaver`.

---

## 6. Future hooks (stubs only)

Rust:

- `MediaProvider` + `NullMediaProvider` in [`src-tauri/src/media/`](src-tauri/src/media/)
- `LyricsProvider` + `NullLyricsProvider` in [`src-tauri/src/lyrics/`](src-tauri/src/lyrics/)

TypeScript contracts (no network): `NowPlaying` / `MediaSource`; `LyricWord` / `LyricLine` / `LyricTimeline` with notes for later Spotify PKCE, YTMDesktop companion WS, and LRCLIB/LRC.

---

## Verification

1. `npm run build` at repo root (all three HTML entries)
2. `cargo check` in `src-tauri` (fix ACL permission IDs if the generated schema lags)
3. Manual test via `npm run tauri dev`: play system audio → player meters, overlay click-through glow, screensaver clock/lyric + Esc, tray restore/quit, settings persist after restart

Out of scope: live Spotify/YTM/LRCLIB, per-monitor overlays, Store packaging, auto-update.
