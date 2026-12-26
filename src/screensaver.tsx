import React from "react";
import ReactDOM from "react-dom/client";
import "./styles/index.css";
import { ScreensaverApp } from "./windows/screensaver/ScreensaverApp";

document.body.dataset.athenaWindow = "screensaver";

ReactDOM.createRoot(document.getElementById("root") as HTMLElement).render(
  <React.StrictMode>
    <ScreensaverApp />
  </React.StrictMode>,
);