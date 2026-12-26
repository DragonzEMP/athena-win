# Athena

Windows-only desktop music visualizer and kinetic lyrics app (Tauri v2, React, TypeScript, Vite, Tailwind CSS).

Remote: [DragonzEMP/athena-win](https://github.com/DragonzEMP/athena-win.git)

## Prerequisites (Windows)

- [Microsoft C++ Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/) — **Desktop development with C++**
- [WebView2 Runtime](https://developer.microsoft.com/microsoft-edge/webview2/) (usually preinstalled on Windows 10 22H2+ / 11)
- [Rust](https://www.rust-lang.org/tools/install) — `stable-x86_64-pc-windows-msvc`
- [Node.js](https://nodejs.org/) LTS

## Workspace

Open [`athena.code-workspace`](athena.code-workspace) in VS Code or Cursor for frontend + `src-tauri` Rust tooling.

## Development

```powershell
npm install
npm run tauri dev
```

## Build

```powershell
npm run build          # Vite frontend (multi-page)
npm run tauri build    # Windows NSIS installer
```

## Frontend entries

| HTML | Entry | Purpose |
|------|--------|---------|
| `index.html` | `src/main.tsx` | Main Athena player window |
| `overlay.html` | `src/overlay.tsx` | Neon glow overlay (Phase 1) |
| `screensaver.html` | `src/screensaver.tsx` | Kinetic lyrics / clock (Phase 1) |

## License

TBD