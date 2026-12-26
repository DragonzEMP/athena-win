import React from "react";
import ReactDOM from "react-dom/client";
import "./styles/index.css";
import { AudioFrameProvider } from "./hooks/AudioFrameContext";
import { OverlayApp } from "./windows/overlay/OverlayApp";

document.body.dataset.athenaWindow = "overlay";

ReactDOM.createRoot(document.getElementById("root") as HTMLElement).render(
  <React.StrictMode>
    <AudioFrameProvider>
      <OverlayApp />
    </AudioFrameProvider>
  </React.StrictMode>,
);