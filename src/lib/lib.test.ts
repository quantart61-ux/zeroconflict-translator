// Pure frontend helpers: connection presets, local-endpoint check, i18n.
import { describe, expect, it } from "vitest";
import { errorMessage, makeT } from "../i18n";
import { fromPreset, isLocalEndpoint, PRESETS, withKind } from "./connections";
import { asCmdError } from "./types";

describe("connections", () => {
  it("presets get unique ids and names", () => {
    const list = [fromPreset("gemini", [])];
    list.push(fromPreset("gemini", list));
    list.push(fromPreset("gemini", list));
    expect(new Set(list.map((c) => c.id)).size).toBe(3);
    expect(new Set(list.map((c) => c.label)).size).toBe(3);
    expect(list[2].id).toBe("gemini_3");
  });

  it("every preset builds a connection of a known kind", () => {
    for (const p of PRESETS) {
      const c = fromPreset(p, []);
      expect(c.enabled).toBe(true);
      expect(["gemini", "openai_compatible", "google_cloud", "deepl", "mock"]).toContain(c.kind);
    }
  });

  it("switching kind resets model and endpoint", () => {
    const g = fromPreset("gemini", []);
    const o = withKind(g, "openai_compatible");
    expect(o.model).toBe("");
    expect(o.endpoint).toBe("https://api.openai.com/v1");
  });

  it("only this PC counts as a local endpoint (mirrors the Rust check)", () => {
    for (const ok of ["http://localhost:20128/v1", "http://127.0.0.1/v1", "http://[::1]:8080/"]) {
      expect(isLocalEndpoint(ok)).toBe(true);
    }
    for (const bad of [
      "https://localhost/v1",
      "http://localhost.evil.com/v1",
      "http://127.0.0.2/v1",
      "http://192.168.1.2:20128/v1",
      "http://user@localhost/v1",
    ]) {
      expect(isLocalEndpoint(bad)).toBe(false);
    }
  });
});

describe("i18n", () => {
  it("fills placeholders as plain text and falls back to Vietnamese", () => {
    const en = makeT("en");
    expect(en("tray.quit")).toBe("Quit");
    expect(en("no.such.key")).toBe("no.such.key");
    expect(makeT("vi")("errors.rate_limited_wait", { secs: 42 })).toContain("42");
  });

  it("unknown error codes show the generic message", () => {
    const t = makeT("en");
    expect(errorMessage(t, "something_new", "x")).toBe(t("errors.unknown"));
    expect(errorMessage(t, null)).toBe(t("errors.unknown"));
  });

  it("a non-numeric wait is never shown", () => {
    const t = makeT("en");
    expect(errorMessage(t, "rate_limited", "<b>soon</b>")).toBe(t("errors.rate_limited"));
  });

  it("anything thrown that is not a command error becomes 'unknown'", () => {
    expect(asCmdError(new Error("boom"))).toEqual({ code: "unknown", detail: null });
    expect(asCmdError("text")).toEqual({ code: "unknown", detail: null });
    expect(asCmdError({ code: "timeout" })).toEqual({ code: "timeout", detail: null });
  });
});
