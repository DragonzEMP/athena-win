---
name: Athena Phase 2
overview: "Implement Athena Phase 2 on the existing Phase 1 MVP: a MediaHub with SMTC fallback, Spotify PKCE, and a loopback YTM/YouTube bridge; auto accent color from artwork; LRCLIB kinetic lyrics with cache and interpolated position; Verci-style visualizer/player polish — all without touching the 60 Hz Raw FFT Channel."
todos:
  - id: settings-schema
    content: Extend Settings/SettingsPatch with autoColor, glow thickness/blur/reactivity, playerMode, spotifyClientId; serde default; TS ipc types
    status: completed
  - id: media-hub-smtc
    content: MediaHub + SMTC WinRT thread, artwork cache, now-playing/accent events, transport commands
    status: completed
  - id: spotify-pkce
    content: Spotify PKCE loopback, DPAPI tokens, 1.5s player poll, connect/disconnect UI
    status: completed
  - id: ytm-bridge
    content: YTMDesktop companion adapter + 127.0.0.1 inbound WS bridge, status in Settings
    status: completed
  - id: auto-color
    content: Rust vibrant accent from artwork; frontend 800ms lerp; overlay uses new glow sliders
    status: completed
  - id: lyrics-engine
    content: LrclibProvider, Lyricsfile/LRC parse, disk cache, lyrics-changed, position interpolation
    status: completed
  - id: player-visualizer-dock
    content: Player dock (compact/visualizer/lyrics), album-art reactive visualizer, transport, kinetic lyrics views
    status: completed
  - id: caps-verify
    content: New permission TOMLs, capability updates, README, npm build + cargo check + manual regression of 60 Hz audio
    status: completed
isProject: false
---

# Athena Phase 2 — Media, Color, Lyrics, Visualizer

Phase 1 at commit `cea116c` already has window/tray/settings, the 48-byte 60 Hz `InvokeResponseBody::Raw` audio path, and stub `MediaProvider` / `LyricsProvider` contracts in [`src-tauri/src/media/mod.rs`](src-tauri/src/media/mod.rs) and [`src-tauri/src/lyrics/mod.rs`](src-tauri/src/lyrics/mod.rs). Phase 2 fills those in and wires the three frontends. **Do not modify** [`src-tauri/src/audio/`](src-tauri/src/audio/) (capture, FFT, pack, publisher).

## Architecture

```mermaid
flowchart TB
  subgraph sources [Media sources]
    SMTC[SMTC WinRT thread]
    Spotify[Spotify PKCE poll 1.5s]
    YTM[YTMDesktop REST plus IPC]
    Bridge[Loopback WS 127.0.0.1]
  end
  SMTC --> Hub[MediaHub]
  Spotify --> Hub
  YTM --> Hub
  Bridge --> Hub
  Hub -->|now-playing event| Wins[main overlay screensaver]
  Hub --> Color[Accent from artwork]
  Hub --> Lyrics[LrclibProvider plus disk cache]
  Color -->|accent-changed| Wins
  Lyrics -->|lyrics-changed| Wins
  Audio[WASAPI FFT 60 Hz Raw Channel] -.-> Wins
```

**Transport rule (unchanged):** 60 Hz audio stays on `Channel` + `Raw` bytes. Now-playing, lyrics, accent, and connector status are infrequent `emit` events plus snapshot commands.

**Runtime split:** spawn a dedicated `tokio` runtime named `athena-media` in `setup`. SMTC stays on its own WinRT/`CoInitializeEx` thread (MTA) and posts snapshots into the hub via `std::sync::mpsc` / `tokio::sync::mpsc`. Never call WinRT or HTTP from the FFT thread.

---

## 1. Media metadata and album art

Keep the existing `NowPlaying` / `MediaSource` camelCase shape. Extend it (both Rust and [`src/types/media.ts`](src/types/media.ts)):

- `accentColor?: string` (`#rrggbb`)
- `artworkPath?: string` (absolute cache file; frontend uses `convertFileSrc`)
- `canPlayPause` / `canSkipNext` / `canSkipPrevious`

Replace `NullMediaProvider` with a real hub. Expand the trait:

```rust
trait MediaProvider: Send + Sync {
    fn id(&self) -> MediaSource;
    fn snapshot(&self) -> NowPlaying;
    fn play_pause(&self);
    fn next(&self);
    fn previous(&self);
}
```

### 1.1 `MediaHub` (source selection)

File: [`src-tauri/src/media/hub.rs`](src-tauri/src/media/hub.rs)

Selection, in order, among sources that currently have a title:

1. Playing Spotify API session (when connected)
2. Playing YTMDesktop / inbound WS session
3. Playing SMTC session (mapped: Spotify.exe → ignore if API connected; Chrome/Edge → `Youtube`; YTMDesktop → `Ytmusic`; else `System`)
4. Otherwise last paused track from the highest-priority source that still has metadata

Emit `now-playing` only on track/source/`isPlaying`/artwork change, plus a **position resync every 2s** while playing (not 60 Hz). `updatedAt` is Unix ms so the frontend can interpolate.

Commands (thin wrappers in [`commands.rs`](src-tauri/src/commands.rs)):

- `get_now_playing` → snapshot
- `media_play_pause` / `media_next` / `media_previous` → route to the **active** provider
- `get_media_status` → `{ smtc, spotify: { connected }, ytm: { available, connected, error? }, bridge: { clients } }`
- `spotify_connect` / `spotify_disconnect`
- `ytm_connect` / `ytm_disconnect` (YTMDesktop companion auth)

### 1.2 SMTC (zero-config fallback)

File: `src-tauri/src/media/smtc.rs`

Use the official `windows` crate (not `gsmtc`/tokio wrappers):

```toml
windows = { version = "0.61", features = [
  "Media_Control", "Foundation", "Foundation_Collections",
  "Storage_Streams", "Win32_System_Com",
  "Win32_Security_Cryptography", "Win32_Foundation"
] }
```

- Dedicated thread: `CoInitializeEx(COINIT_MULTITHREADED)`, `GlobalSystemMediaTransportControlsSessionManager::RequestAsync()?.get()?`
- Subscribe to `CurrentSessionChanged`, `MediaPropertiesChanged`, `PlaybackInfoChanged`, `TimelinePropertiesChanged`
- Poll timeline **at 1s**, never millisecond-rate (WinRT heap-corruption risk)
- Map title/artist/album, playback status, position/duration, thumbnail
- Thumbnail: `IRandomAccessStream` → bytes → `%APPDATA%\com.dragonzemp.athena\artwork\{sig}.jpg`
- Transport: `TryTogglePlayPauseAsync` / `TrySkipNextAsync` / `TrySkipPreviousAsync`

This is what makes Spotify Desktop, Chrome/YouTube, and Edge work with **no API keys**.

### 1.3 Spotify Web API (PKCE)

File: `src-tauri/src/media/spotify.rs`

- **Client ID only** (no secret): Settings field `spotifyClientId`, plus optional env `ATHENA_SPOTIFY_CLIENT_ID` for local `.env` (already gitignored). Ship [`.env.example`](.env.example); never commit a real ID or tokens.
- Redirect: `http://127.0.0.1:4180/callback` (loopback IPv4; `localhost` is rejected by Spotify). Bind **127.0.0.1 only**, 120s timeout, single-use.
- PKCE S256 (`rand` + `sha2` + `base64` url-safe). Open authorize URL with existing `tauri-plugin-opener` (main window only).
- Scopes: `user-read-currently-playing user-read-playback-state user-modify-playback-state`
- Poll `GET https://api.spotify.com/v1/me/player` every **1.5s**; honor `Retry-After` on 429; refresh access token on 401
- Interpolate `progress_ms` locally on the frontend (hub still sends snapshot `positionMs` + `updatedAt`)
- Tokens: DPAPI `CryptProtectData` blob at `app_data/secrets/spotify.tokens.bin` — **not** `settings.json`
- Transport: `PUT /v1/me/player/play|pause`, `POST /v1/me/player/next|previous`
- Download album image into the artwork cache for color extraction

Document in README: create a Spotify dashboard app, register `http://127.0.0.1:4180/callback`, paste Client ID in Settings.

### 1.4 YouTube / YouTube Music loopback bridge

Two adapters, both normalized to `NowPlaying`:

**A. YTMDesktop companion** (`src-tauri/src/media/ytm.rs`) — first-class YTM:

- Probe `GET http://127.0.0.1:9863/metadata` (no auth) for presence. Always use IPv4 `127.0.0.1`, never `localhost`.
- Connect: `POST /api/v1/auth/requestcode` with `appId=athena`, `appName=Athena`, `appVersion=0.1.0`, then `POST /api/v1/auth/request` (user clicks Allow in YTMDesktop; 30s timeout). Store token via DPAPI (`secrets/ytm.token.bin`).
- State: `GET /api/v1/state` every 1s (Socket.IO is a poor Rust fit; skip it). If named pipe `\\.\pipe\ytmdesktop-ipc` exists (YTMDesktop ≥ 2.1), prefer that read-only IPC for push updates and keep REST for commands.
- Map `player.trackState` (1 = playing), `videoProgress` seconds → `positionMs`, title/artist/album/thumbnails.
- Commands: `POST /api/v1/command` `{ "command": "playPause"|"next"|"previous" }`
- Settings UI: “YTM bridge: companion missing | waiting for allow | connected”

**B. Generic inbound WebSocket** (`src-tauri/src/media/bridge.rs`) — YouTube/Chrome companions:

- Listen `127.0.0.1:4181` only (`tokio-tungstenite`). No LAN bind.
- JSON text frames matching `NowPlaying` (camelCase). Last writer wins until socket closes.
- Document the schema in README so a future Chrome extension can push richer position than SMTC.

Chrome/YouTube **without** a companion still work immediately via SMTC.

### 1.5 Artwork + asset protocol

Enable Tauri asset protocol in [`src-tauri/tauri.conf.json`](src-tauri/tauri.conf.json):

```json
"security": {
  "assetProtocol": {
    "enable": true,
    "scope": ["$APPDATA/com.dragonzemp.athena/artwork/**"]
  },
  "csp": null
}
```

Keep CSP `null` in Phase 2 so Vite HMR still works. Images load via `convertFileSrc(artworkPath)` or https CDN URLs. All HTTP stays in Rust (`reqwest` rustls) — **do not** add `tauri-plugin-http`.

---

## 2. Auto-matching glow color

File: `src-tauri/src/media/color.rs`

On new artwork bytes: decode with `image` (jpeg/png/webp), downscale to ~64px, histogram in HSV, pick the **most saturated / high-value** bin (skip near-black/gray/white). Write `accentColor` onto the hub snapshot and emit `accent-changed` `{ hex }`.

Settings additions (persist; `#[serde(default)]` on the whole `Settings` struct so old `settings.json` still loads):

- `autoColorFromArtwork: bool` (default **true**)
- `glowThickness: f32` 0–1 (default 0.5)
- `glowBlur: f32` 0–1 (default 0.5)
- `glowReactivity: f32` 0–1 (default 0.7)

**Do not overwrite** persisted `glowColor`. Overlay / player / screensaver choose:

`displayColor = autoColorFromArtwork && accentHex ? accentHex : glowColor`

Frontend [`src/hooks/useAccentColor.ts`](src/hooks/useAccentColor.ts): lerp RGB over ~800ms on rAF so neon edges, player accent, and screensaver glow **crossfade** instead of snapping. Overlay already paints every frame in [`OverlayApp.tsx`](src/windows/overlay/OverlayApp.tsx) — replace hardcoded `spread = 24 + glow * 80` with thickness/blur/reactivity from settings:

- thickness → inset spread
- blur → shadow blur
- reactivity → mix of `bass + beat` vs baseline (`energy = bass * reactivity + beat * reactivity`)

---

## 3. Synced kinetic lyrics

Replace `NullLyricsProvider`. Files: `lyrics/lrclib.rs`, `lyrics/parse.rs`, `lyrics/cache.rs`, rewrite [`lyrics/mod.rs`](src-tauri/src/lyrics/mod.rs).

- `GET https://lrclib.net/api/get?track_name&artist_name&album_name&duration` (`duration` in **seconds**, ±2s match). User-Agent: `Athena/0.1.0 (https://github.com/DragonzEMP/athena-win)`
- Preference: `hasWordSync` + parse `lyricsfile` YAML (`lines[].words[].start_ms`) → else parse `syncedLyrics` LRC → else `plainLyrics` as one block with `startMs: 0`
- Instrumental / 404 → empty timeline (screensaver keeps clock + edge glow)
- Cache: `app_data/lyrics/{sha256(title|artist|album|dur_s)}.json` of `LyricTimeline`
- Hub track-id change triggers fetch on the media runtime; emit `lyrics-changed`. Commands: `get_lyrics`

Frontend interpolation ([`src/hooks/useNowPlaying.ts`](src/hooks/useNowPlaying.ts)):

```
positionMs = snapshot.positionMs + (isPlaying ? Date.now() - updatedAt : 0)
```

Drive kinetic highlight from rAF, not from poll ticks. Binary-search current line/word. Shared renderer `src/components/KineticLyrics.tsx`:

- Word-sync: current word scale + glow; neighbors dim
- Line-sync: current line full opacity; previous/next fade, slight `translateY` + blur
- Transitions: opacity/transform 400–700ms ease-out (matches screensaver placeholder)

**Screensaver** ([`ScreensaverApp.tsx`](src/windows/screensaver/ScreensaverApp.tsx)): keep pure black, top date/clock, subtle edge glow; replace the placeholder string with `KineticLyrics`. Esc / mouse-move after 1s grace unchanged.

**Player Lyrics view:** same renderer, smaller type, with title/artist above.

---

## 4. Visualizer and UI polish

Player stays 380×520 (optional `set_size` height bump on lyrics mode: 640). Bottom floating dock ([`src/windows/player/PlayerDock.tsx`](src/windows/player/PlayerDock.tsx)) switches `playerMode: "compact" | "visualizer" | "lyrics"` (persisted).

- **Compact:** now-playing row (art, title, artist, source badge) + existing meters/spectrum + overlay/screensaver buttons
- **Visualizer:** audio-reactive album-art centerpiece — CSS `scale` pulse from `bass + beat` (read `frameRef`, not 10 Hz `display`), bloom via `filter: blur` duplicate layer, RGB-split via three blended copies with `translate` offsets from `bass`/`beat` (`mix-blend-mode: screen`). No new npm deps.
- **Lyrics:** kinetic view + mini transport

Transport bar (play/pause, prev, next) visible when `canPlayPause` etc. are true.

[`SettingsPopover.tsx`](src/windows/player/SettingsPopover.tsx) adds:

- Auto-color from artwork toggle (disables/labels the manual picker while on)
- Glow thickness / intensity / blur / reactivity sliders
- Spotify: Client ID input, Connect / Disconnect, connected state
- YTM: companion status + Connect (triggers Allow prompt) / Disconnect

---

## 5. Security, capabilities, dependencies, verification

### New Cargo deps (`src-tauri/Cargo.toml`)

- `tokio` (`rt-multi-thread`, `time`, `net`, `sync`, `macros`)
- `reqwest` 0.12 (`json`, `rustls-tls`, default-features off)
- `windows` 0.61 (features listed above)
- `image` 0.25 (`jpeg`, `png`, `webp`)
- `sha2`, `base64`, `rand`, `urlencoding`
- `serde_yaml` (Lyricsfile)
- `tokio-tungstenite` + `futures-util` (inbound WS only)
- `hex` (cache keys)

No new npm packages.

### New permission TOML files

Mirror existing style in [`src-tauri/permissions/`](src-tauri/permissions/):

- `allow-get-now-playing.toml`
- `allow-get-media-status.toml`
- `allow-media-play-pause.toml` / `allow-media-next.toml` / `allow-media-previous.toml`
- `allow-spotify-connect.toml` / `allow-spotify-disconnect.toml`
- `allow-ytm-connect.toml` / `allow-ytm-disconnect.toml`
- `allow-get-lyrics.toml`

### Capability updates

[`src-tauri/capabilities/main.json`](src-tauri/capabilities/main.json) — add all of the above, plus `core:window:allow-set-size` (lyrics height). Keep `opener:default` for the Spotify authorize URL.

[`src-tauri/capabilities/overlay.json`](src-tauri/capabilities/overlay.json) — add **only** `allow-get-now-playing` (initial accent). Events already covered by `core:event:allow-listen`. No media-control, no opener, no window-create.

[`src-tauri/capabilities/screensaver.json`](src-tauri/capabilities/screensaver.json) — add `allow-get-now-playing`, `allow-get-lyrics`. Keep `allow-close-screensaver`. No playback control.

Secrets dir is never in git (`secrets/` under app data, not the repo). Add `src-tauri/.env` to gitignore if a build-time Client ID is used.

### Verification (no audio regression)

1. `npm run build` (all three HTML entries)
2. `cargo check` in `src-tauri`
3. Manual `npm run tauri dev`:
   - Play system audio → player meters still ~60 Hz, overlay glow still click-through
   - Chrome YouTube / Edge / Spotify Desktop with **no** API keys → SMTC now-playing + art + auto color
   - Spotify Connect → PKCE loopback → poll + interpolated lyrics
   - YTMDesktop companion Allow → status “connected” + transport
   - Track change → lyrics fetch/cache, word/line highlight does not stutter
   - Auto-color off → manual picker restored; on → 800ms crossfade
   - Dock: Compact / Visualizer / Lyrics
   - Screensaver: clock + kinetic lyrics; Esc / mouse still closes
   - Tray restore/quit, settings persist including new fields

### Implementation order

1. Settings schema + serde defaults + popover sliders (UI can land before live media)
2. Token vault + MediaHub skeleton + `now-playing` events
3. SMTC provider (unblocks zero-config demo)
4. Artwork cache + color extractor + overlay/screensaver crossfade
5. Spotify PKCE + commands
6. YTMDesktop + inbound WS
7. LRCLIB + cache + interpolation hooks
8. Player dock, visualizer, lyrics view, screensaver renderer
9. Capabilities + README + verify

Out of scope: Chrome extension, per-monitor overlays, Store packaging, auto-update, Socket.IO client.
