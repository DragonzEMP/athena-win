import React from "react";
import ReactDOM from "react-dom/client";
import App from "./App";
import "./styles/index.css";

document.body.dataset.athenaWindow = "player";

ReactDOM.createRoot(document.getElementById("root") as HTMLElement).render(
  <React.StrictMode>
    <App />
  </React.StrictMode>,
);