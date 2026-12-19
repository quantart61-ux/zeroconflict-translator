import { StrictMode } from "react";
import { createRoot } from "react-dom/client";
import "../../styles/tokens.css";
import "../../styles/base.css";
import "../../components/components.css";
import "./quick-input.css";
import { QuickInputApp } from "./QuickInputApp";

createRoot(document.getElementById("root")!).render(
  <StrictMode>
    <QuickInputApp />
  </StrictMode>,
);
