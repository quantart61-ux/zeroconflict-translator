import { useEffect, useRef, useState } from "react";
import type { PointerEvent as ReactPointerEvent } from "react";
import { getCurrentWebviewWindow } from "@tauri-apps/api/webviewWindow";
import { useT } from "../../i18n";
import { ipc } from "../../lib/ipc";
import type { RegionOpen } from "../../lib/types";

type OpenPayload = RegionOpen;

interface Box {
  x: number;
  y: number;
  w: number;
  h: number;
}

/** Smallest box accepted (matches the backend's minimum at 100% scale). */
const MIN_W = 40;
const MIN_H = 14;

function norm(b: Box): Box {
  return {
    x: b.w < 0 ? b.x + b.w : b.x,
    y: b.h < 0 ? b.y + b.h : b.y,
    w: Math.abs(b.w),
    h: Math.abs(b.h),
  };
}

/**
 * Region picker: a dimmed layer over the whole monitor. Drag a box around the
 * text to read (a game's chat box); Enter keeps the saved one, Esc cancels.
 */
export function RegionApp() {
  const [open, setOpen] = useState<OpenPayload | null>(null);
  const [box, setBox] = useState<Box | null>(null);
  const start = useRef<{ x: number; y: number } | null>(null);
  const sent = useRef(false);

  useEffect(() => {
    const win = getCurrentWebviewWindow();
    const show = (p: OpenPayload) => {
      sent.current = false;
      start.current = null;
      setBox(null);
      setOpen(p);
    };
    const unOpen = win.listen<OpenPayload>("region:open", (ev) => show(ev.payload));
    // Closed by the app (Esc hotkey, hotkey again, idle, tray): forget it.
    const unClose = win.listen("region:close", () => {
      start.current = null;
      setBox(null);
      setOpen(null);
    });
    // The open event may have been sent while this page was still loading.
    void ipc
      .regionState()
      .then((p) => {
        if (p) show(p);
      })
      .catch(() => {});
    return () => {
      void unOpen.then((f) => f());
      void unClose.then((f) => f());
    };
  }, []);

  // The window stays hidden until this page has drawn; then the app shows it.
  useEffect(() => {
    if (open) void ipc.regionReady(open.session).catch(() => {});
  }, [open]);

  const finish = (b: Box | null) => {
    if (sent.current) return;
    sent.current = true;
    setOpen(null);
    setBox(null);
    if (b) void ipc.regionPick(b.x, b.y, b.w, b.h);
    else void ipc.regionCancel();
  };

  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if (!open) return;
      if (e.key === "Escape") {
        e.preventDefault();
        finish(null);
      } else if (e.key === "Enter" && open.current && !start.current) {
        e.preventDefault();
        const [x, y, w, h] = open.current;
        finish({ x, y, w, h });
      }
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [open]);

  const onDown = (e: ReactPointerEvent<HTMLDivElement>) => {
    if (e.button !== 0) return;
    e.currentTarget.setPointerCapture(e.pointerId);
    start.current = { x: e.clientX, y: e.clientY };
    setBox({ x: e.clientX, y: e.clientY, w: 0, h: 0 });
  };
  const onMove = (e: ReactPointerEvent<HTMLDivElement>) => {
    const s = start.current;
    if (!s) return;
    setBox({ x: s.x, y: s.y, w: e.clientX - s.x, h: e.clientY - s.y });
  };
  const onUp = (e: ReactPointerEvent<HTMLDivElement>) => {
    const s = start.current;
    start.current = null;
    if (!s) return;
    const b = norm({ x: s.x, y: s.y, w: e.clientX - s.x, h: e.clientY - s.y });
    if (b.w < MIN_W || b.h < MIN_H) {
      setBox(null); // too small (a click): keep picking
      return;
    }
    finish(b);
  };

  // Before the early return: hooks run on every render.
  const t = useT(open?.uiLang ?? "vi");
  if (!open) return <div className="region-root region-root--idle" />;
  const shown = box ? norm(box) : null;
  const cur = open.current;

  return (
    <div className="region-root" onPointerDown={onDown} onPointerMove={onMove} onPointerUp={onUp}>
      {shown ? (
        <div className="region-box" style={{ left: shown.x, top: shown.y, width: shown.w, height: shown.h }} />
      ) : (
        <div className="region-dim" />
      )}
      {!shown && cur && (
        <div className="region-current" style={{ left: cur[0], top: cur[1], width: cur[2], height: cur[3] }}>
          <span>{t("region.current")}</span>
        </div>
      )}
      <div className="region-hint" role="status">
        <strong>{t("region.hint")}</strong>
        <span>{cur ? t("region.keys") : t("region.keysFirst")}</span>
      </div>
    </div>
  );
}
