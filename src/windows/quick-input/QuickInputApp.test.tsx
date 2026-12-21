// Quick-Input Bar: IME safety (Vietnamese Telex/VNI, Pinyin, Hangul), submit,
// cancel and plain-text rendering. The Tauri bridge is a test double.
import { act, cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

const ipcMock = vi.hoisted(() => ({
  quickInputState: vi.fn(),
  quickInputSubmit: vi.fn(),
  quickInputFast: vi.fn(),
  quickInputRefine: vi.fn(),
  quickInputFinish: vi.fn(),
  quickInputCancel: vi.fn(),
  quickInputRecall: vi.fn(),
  quickInputSetTarget: vi.fn(),
}));

vi.mock("../../lib/ipc", () => ({ ipc: ipcMock }));
vi.mock("@tauri-apps/api/webviewWindow", () => ({
  getCurrentWebviewWindow: () => ({ listen: () => Promise.resolve(() => undefined) }),
}));

import { QuickInputApp } from "./QuickInputApp";

function input(): HTMLInputElement {
  return screen.getByRole("textbox") as HTMLInputElement;
}

async function renderBar() {
  render(<QuickInputApp />);
  await act(async () => undefined);
}

beforeEach(() => {
  ipcMock.quickInputState.mockResolvedValue({
    nativeLang: "vi",
    targetLang: "en",
    cycle: ["en", "zh-CN", "ko"],
    uiLang: "en",
    session: 7,
  });
  ipcMock.quickInputFast.mockResolvedValue(null);
  ipcMock.quickInputSubmit.mockResolvedValue({
    mode: "sent",
    translated: "Where are you?",
    targetLang: "en",
    sourceBadge: "VI",
    offline: false,
  });
  ipcMock.quickInputCancel.mockResolvedValue(undefined);
  ipcMock.quickInputFinish.mockResolvedValue(undefined);
  ipcMock.quickInputSetTarget.mockResolvedValue(undefined);
  ipcMock.quickInputRecall.mockResolvedValue("bạn đang ở đâu");
});

afterEach(() => {
  cleanup();
  vi.useRealTimers();
});

describe("IME safety", () => {
  it("Enter that confirms a composition never submits", async () => {
    await renderBar();
    const el = input();
    fireEvent.change(el, { target: { value: "bạn ở đâu" } });
    fireEvent.compositionStart(el);
    fireEvent.keyDown(el, { key: "Enter" });
    expect(ipcMock.quickInputSubmit).not.toHaveBeenCalled();
  });

  it("an Enter the IME repeats right after composition end is ignored", async () => {
    await renderBar();
    const el = input();
    fireEvent.change(el, { target: { value: "안녕하세요" } });
    fireEvent.compositionStart(el);
    fireEvent.compositionEnd(el);
    fireEvent.keyDown(el, { key: "Enter" });
    expect(ipcMock.quickInputSubmit).not.toHaveBeenCalled();
  });

  it("keyCode 229 (IME processing) is never treated as Enter or Esc", async () => {
    await renderBar();
    const el = input();
    fireEvent.change(el, { target: { value: "ni hao" } });
    fireEvent.keyDown(el, { key: "Enter", keyCode: 229 });
    fireEvent.keyDown(el, { key: "Escape", keyCode: 229 });
    expect(ipcMock.quickInputSubmit).not.toHaveBeenCalled();
    expect(ipcMock.quickInputCancel).not.toHaveBeenCalled();
    expect(el.value).toBe("ni hao");
  });

  it("Enter submits once composition is over", async () => {
    await renderBar();
    const el = input();
    fireEvent.change(el, { target: { value: "  bạn ở đâu  " } });
    fireEvent.compositionStart(el);
    fireEvent.compositionEnd(el);
    await new Promise((r) => setTimeout(r, 150));
    await act(async () => {
      fireEvent.keyDown(el, { key: "Enter" });
    });
    expect(ipcMock.quickInputSubmit).toHaveBeenCalledWith("bạn ở đâu", "en", false, false);
  });
});

describe("submit and cancel", () => {
  it("Shift+Enter asks the AI even for known words", async () => {
    await renderBar();
    fireEvent.change(input(), { target: { value: "gg" } });
    await act(async () => {
      fireEvent.keyDown(input(), { key: "Enter", shiftKey: true });
    });
    expect(ipcMock.quickInputSubmit).toHaveBeenCalledWith("gg", "en", false, true);
  });

  it("empty or blank text sends nothing", async () => {
    await renderBar();
    fireEvent.change(input(), { target: { value: "   " } });
    fireEvent.keyDown(input(), { key: "Enter" });
    expect(ipcMock.quickInputSubmit).not.toHaveBeenCalled();
  });

  it("Esc cancels with the session id and clears the draft", async () => {
    await renderBar();
    fireEvent.change(input(), { target: { value: "draft text" } });
    fireEvent.keyDown(input(), { key: "Escape" });
    expect(ipcMock.quickInputCancel).toHaveBeenCalledWith(7, "draft text");
    expect(input().value).toBe("");
  });

  it("Tab cycles the target language", async () => {
    await renderBar();
    fireEvent.keyDown(input(), { key: "Tab" });
    expect(ipcMock.quickInputSetTarget).toHaveBeenCalledWith("zh-CN");
  });

  it("Up on an empty bar recalls the last draft, capped at 500 chars", async () => {
    ipcMock.quickInputRecall.mockResolvedValue("x".repeat(900));
    await renderBar();
    await act(async () => {
      fireEvent.keyDown(input(), { key: "ArrowUp" });
    });
    expect(input().value).toHaveLength(500);
  });

  it("a pasted message is flagged as pasted (read mode, not sent)", async () => {
    await renderBar();
    fireEvent.paste(input());
    fireEvent.change(input(), { target: { value: "你在哪里" } });
    await act(async () => {
      fireEvent.keyDown(input(), { key: "Enter" });
    });
    expect(ipcMock.quickInputSubmit).toHaveBeenCalledWith("你在哪里", "en", true, false);
  });

  it("errors show a localized message, never the raw server text", async () => {
    ipcMock.quickInputSubmit.mockRejectedValue({ code: "invalid_api_key", detail: "server said: sk-secret" });
    await renderBar();
    fireEvent.change(input(), { target: { value: "hello there" } });
    await act(async () => {
      fireEvent.keyDown(input(), { key: "Enter" });
    });
    const alert = screen.getByRole("alert");
    expect(alert.textContent).not.toContain("sk-secret");
    expect(alert.textContent?.length).toBeGreaterThan(5);
  });
});

describe("plain text only", () => {
  it("a translation that looks like HTML is shown as text, never parsed", async () => {
    const evil = '<img src=x onerror="alert(1)"><b>bold</b>';
    ipcMock.quickInputSubmit.mockResolvedValue({
      mode: "sent",
      translated: evil,
      targetLang: "en",
      sourceBadge: "VI",
      offline: false,
    });
    const { container } = render(<QuickInputApp />);
    await act(async () => undefined);
    fireEvent.change(input(), { target: { value: "xin chào" } });
    await act(async () => {
      fireEvent.keyDown(input(), { key: "Enter" });
    });
    expect(container.querySelector("img")).toBeNull();
    expect(container.querySelector("b")).toBeNull();
    expect(container.textContent).toContain(evil);
  });
});
