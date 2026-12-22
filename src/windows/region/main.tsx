import { StrictMode } from "react";
import { createRoot } from "react-dom/client";
import "../../styles/tokens.css";
import "../../styles/base.css";
import "../../components/components.css";
import "./region.css";
import { RegionApp } from "./RegionApp";

createRoot(document.getElementById("root")!).render(
  <StrictMode>
    <RegionApp />
  </StrictMode>,
);