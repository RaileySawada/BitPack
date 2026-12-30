import React from "react";
import ReactDOM from "react-dom/client";
import { BitPackApp } from "./app/BitPackApp";

ReactDOM.createRoot(document.getElementById("root") as HTMLElement).render(
  <React.StrictMode>
    <BitPackApp />
  </React.StrictMode>,
);
