---
name: Athena Verci UI
overview: "Redesign Athena’s player, overlay, and screensaver toward a Verci-like cinematic look: artwork-led stages, large kinetic lyrics, and minimal chrome, while leaving the 60 Hz audio path and shared hooks unchanged."
todos:
  - id: visual-tokens
    content: Update Athena tokens, type, and shared artwork-wash styles in src/styles/index.css
    status: completed
  - id: kinetic-lyrics
    content: Upgrade KineticLyrics to karaoke-style word lighting and cinematic player/screensaver sizes
    status: completed
  - id: player-shell
    content: Rebuild PlayerApp, dock, transport, visualizer, and settings as a cinematic Verci-like player; move meters into Settings
    status: completed
  - id: window-size
    content: Enlarge main window in tauri.conf.json and PlayerApp setSize calls
    status: completed
  - id: overlay-glow
    content: Polish NeonEdgeGlow while keeping OverlayApp glow-only and click-through
    status: completed
  - id: screensaver-stage
    content: Restyle ScreensaverApp lyrics-first with ambient artwork wash; keep dismiss behavior
    status: completed
  - id: verify-ui
    content: npm run build, cargo check, and manual tauri dev pass across all three windows
    status: completed
isProject: false
---

# Athena Verci-style UI redesign

Inspection confirmed the live UI. There is no [`src/windows/main/`](src/windows/main/); the `main` window is [`src/windows/player/PlayerApp.tsx`](src/windows/player/PlayerApp.tsx). Overlay is glow-only in [`src/windows/overlay/OverlayApp.tsx`](src/windows/overlay/OverlayApp.tsx). Screensaver is clock + art + lyrics in [`src/windows/screensaver/ScreensaverApp.tsx`](src/windows/screensaver/ScreensaverApp.tsx). Window flags live in [`src-tauri/src/windows/mod.rs`](src-tauri/src/windows/mod.rs) and [`src-tauri/tauri.conf.json`](src-tauri/tauri.conf.json).

Direction: all three windows, closer to Verci — cinematic artwork, large kinetic lyrics, minimal chrome. Overlay stays a click-through 4-edge neon glow (Athena’s overlay identity). Lyrics stay on the player and screensaver.

## Constraints

- Do not edit [`src-tauri/src/audio/`](src-tauri/src/audio/).
- Keep hook contracts and call sites for `useNowPlaying()`, `useAccentColor()`, `useSettings()`, and `AudioFrameContext` / `useAudioFrame()` in all three windows.
- Keep overlay `set_ignore_cursor_events(true)`, screensaver Esc / mouse-move dismiss, tray, and existing IPC.
- No new npm packages. Frontend-only plus main-window size in Tauri config.

```mermaid
flowchart LR
  Hooks[useNowPlaying useAccentColor useSettings AudioFrameContext]
  Player[main PlayerApp]
  Overlay[overlay NeonEdgeGlow]
  Saver[screensaver clock plus lyrics]
  Hooks --> Player
  Hooks --> Overlay
  Hooks --> Saver
```

## Visual system

Update tokens and type in [`src/styles/index.css`](src/styles/index.css):

- Near-black stage, large display type, muted secondary text, accent from `--athena-accent-live`.
- Shared artwork wash: full-bleed blurred cover, dark vignette, readable lyrics on top.
- Overlay body stays transparent; screensaver body stays opaque black.

## Kinetic lyrics

Upgrade [`src/components/KineticLyrics.tsx`](src/components/KineticLyrics.tsx) so words light as they are sung:

- Word-sync: already-sung words stay lit, current word scales and glows, upcoming words stay dim.
- Line-sync: current line large and sharp; previous/next fade, blur, and shift.
- Sizes: `player` becomes cinematic (large type); `screensaver` stays the largest; keep the existing props so player and screensaver keep working.

## Player (`main`)

Rebuild [`PlayerApp.tsx`](src/windows/player/PlayerApp.tsx) as a cinematic shell:

- Full-window artwork wash, thin drag titlebar, hide/minimize only.
- Default stage: large art, title/artist, kinetic lyrics, floating transport.
- Keep persisted modes `compact` | `visualizer` | `lyrics` from [`PlayerDock.tsx`](src/windows/player/PlayerDock.tsx), restyled as a quiet overlay control:
  - `compact`: now-playing + lyrics (meters leave the main stage).
  - `visualizer`: reactive album art via existing [`AlbumVisualizer.tsx`](src/windows/player/AlbumVisualizer.tsx), polished to match.
  - `lyrics`: lyrics-first, art as wash.
- Move capture status, meters, and spectrum into [`SettingsPopover.tsx`](src/windows/player/SettingsPopover.tsx) as a diagnostics section. Keep Spotify/YTM, glow, clock, and overlay controls.
- Restyle [`TransportBar.tsx`](src/windows/player/TransportBar.tsx) as a floating pill.
- Enlarge the default `main` window in [`tauri.conf.json`](src-tauri/tauri.conf.json) from 380×520 to about 920×640 so large lyrics fit. Update the `setSize` calls in `PlayerApp` to the same footprint. Window stays resizable and undecorated.

## Overlay

Keep [`OverlayApp.tsx`](src/windows/overlay/OverlayApp.tsx) as glow-only and click-through. Polish [`NeonEdgeGlow.tsx`](src/components/NeonEdgeGlow.tsx) for a cleaner cinematic edge: same settings (`glowIntensity`, `glowThickness`, `glowBlur`, `glowReactivity`) and the same `useAudioReactiveGlow` + accent color path. Overlay capabilities stay unchanged (no lyrics permission).

## Screensaver

Restyle [`ScreensaverApp.tsx`](src/windows/screensaver/ScreensaverApp.tsx) lyrics-first:

- Artwork as ambient wash only; drop the competing large cover card.
- Small date/clock at the top; title/artist quiet; kinetic lyrics dominate the center.
- Keep `NeonEdgeGlow`, `clock24h`, Esc, 1.5s grace, 20px mouse dismiss, and `closeScreensaver()`.

## Out of scope

- Verci’s 16 lyric styles, floating desktop lyrics on the overlay, per-monitor overlays, lyric timing nudge.
- Rust media/lyrics/audio changes, new settings fields, new capabilities.

## Verification

1. `npm run build` (all three HTML entries) and `cargo check` in `src-tauri`.
2. `npm run tauri dev`: play audio and confirm meters still update from the 60 Hz channel (now in Settings), overlay glow stays click-through, screensaver clock/lyrics and Esc still work.
3. Exercise player modes, transport, settings, auto-color, and track change. Confirm `useNowPlaying` / `useAccentColor` / `useSettings` / audio frames still drive all three windows.
4. If the player is reachable in the IDE browser, check layout there; Tauri IPC still needs `tauri dev` for a full pass.