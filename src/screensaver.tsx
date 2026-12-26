import React from "react";
import ReactDOM from "react-dom/client";
import "./styles/index.css";

document.body.dataset.athenaWindow = "screensaver";

function ScreensaverPlaceholder() {
  return (
    <main className="flex min-h-screen flex-col items-center justify-center gap-2 p-8">
      <p className="text-4xl font-light tracking-tight text-athena-text">
        Athena
      </p>
      <p className="text-sm text-athena-text-muted">
        Kinetic lyrics / clock screensaver (Phase 1)
      </p>
    </main>
  );
}

ReactDOM.createRoot(document.getElementById("root") as HTMLElement).render(
  <React.StrictMode>
    <ScreensaverPlaceholder />
  </React.StrictMode>,
);