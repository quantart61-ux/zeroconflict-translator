import { StrictMode } from "react";
import { createRoot } from "react-dom/client";
import "../../styles/tokens.css";
import "../../styles/base.css";
import "../../components/components.css";
import "./toast.css";
import { ToastApp } from "./ToastApp";

createRoot(document.getElementById("root")!).render(
  <StrictMode>
    <ToastApp />
  </StrictMode>,
);
