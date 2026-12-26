import React from "react";
import ReactDOM from "react-dom/client";
import "./styles/index.css";

document.body.dataset.athenaWindow = "overlay";

function OverlayPlaceholder() {
  return (
    <main className="flex min-h-screen items-center justify-center p-6">
      <p className="athena-glass px-4 py-2 text-sm text-athena-text-muted">
        Athena overlay (Phase 1)
      </p>
    </main>
  );
}

ReactDOM.createRoot(document.getElementById("root") as HTMLElement).render(
  <React.StrictMode>
    <OverlayPlaceholder />
  </React.StrictMode>,
);