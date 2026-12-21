// Toast card: translated text from the network is rendered as plain text.
import { cleanup, render } from "@testing-library/react";
import { afterEach, describe, expect, it } from "vitest";
import type { ToastPayload } from "../../lib/types";
import { ToastCard } from "./ToastCard";
import type { Item } from "./ToastApp";

function item(over: Partial<ToastPayload>): Item {
  return {
    toast: {
      id: 1,
      kind: "translation",
      sourceBadge: "EN",
      targetBadge: "VI",
      text: "Xin chào",
      subtext: null,
      provider: "gemini",
      errorCode: null,
      errorDetail: null,
      durationMs: 6000,
      busy: false,
      fontSize: 15,
      opacity: 0.9,
      corner: "bottom-right",
      follow: false,
      uiLang: "vi",
      ...over,
    } as ToastPayload,
    leaving: false,
    pinned: false,
    remaining: 6000,
    startedAt: 0,
    run: 0,
  };
}

afterEach(cleanup);

describe("ToastCard", () => {
  it("renders HTML-looking translations as literal text", () => {
    const evil = '<script>alert(1)</script><img src=x onerror=alert(2)><a href="javascript:x">x</a>';
    const { container } = render(<ToastCard item={item({ text: evil })} open={false} />);
    expect(container.querySelector("script, img, a")).toBeNull();
    expect(container.querySelector(".toast__text")?.textContent).toBe(evil);
  });

  it("the back-translation line is plain text too", () => {
    const { container } = render(
      <ToastCard item={item({ kind: "sent", text: "Hi", subtext: "<i>xin chào</i>" })} open={false} />,
    );
    expect(container.querySelector("i")).toBeNull();
    expect(container.textContent).toContain("<i>xin chào</i>");
  });

  it("errors show the localized message for the code, not the detail text", () => {
    const { container } = render(
      <ToastCard item={item({ kind: "error", text: "", errorCode: "timeout", errorDetail: "raw body" })} open={false} />,
    );
    expect(container.textContent).not.toContain("raw body");
    expect(container.querySelector(".toast--error")).not.toBeNull();
  });

  it("a pinned card has no countdown bar", () => {
    const pinned = { ...item({}), pinned: true };
    const { container } = render(<ToastCard item={pinned} open />);
    expect(container.querySelector(".toast__progress")).toBeNull();
    expect(container.querySelector(".toast--pinned")).not.toBeNull();
  });
});
