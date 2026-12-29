import React from "react";
import ReactDOM from "react-dom/client";
import "./styles/index.css";
import { AudioFrameProvider } from "./hooks/AudioFrameContext";
import { BlackoutApp } from "./windows/blackout/BlackoutApp";

document.body.dataset.athenaWindow = "screensaver";

ReactDOM.createRoot(document.getElementById("root") as HTMLElement).render(
  <React.StrictMode>
    <AudioFrameProvider>
      <BlackoutApp />
    </AudioFrameProvider>
  </React.StrictMode>,
);