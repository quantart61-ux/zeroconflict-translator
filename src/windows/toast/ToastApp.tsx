import { useEffect, useLayoutEffect, useRef, useState } from "react";
import { getCurrentWebviewWindow } from "@tauri-apps/api/webviewWindow";
import { ipc } from "../../lib/ipc";
import type { ToastCorner, ToastPayload } from "../../lib/types";
import { ToastCard } from "./ToastCard";

/** Cards visible at once: the newest, plus one the user pinned. */
const MAX_STACK = 2;
const EXIT_MS = 140;
/** After the cursor leaves a card (or it is unpinned), it stays at least this long. */
const RESUME_MIN_MS = 1500;

export interface Item {
  toast: ToastPayload;
  leaving: boolean;
  pinned: boolean;
  /** Time left when the timer was last (re)started, and when that was. */
  remaining: number;
  startedAt: number;
  /** Bumped on every timer restart: restarts the progress bar. */
  run: number;
}

/**
 * The read popup.
 * - A new translation replaces what is on screen at once (a pinned card stays),
 *   so fast copying never waits for an old card to time out.
 * - A double copy shows a "translating" mark right away (card, or dots on the
 *   current card) until its answer arrives.
 * - Cursor over a card (backend tells us): its timer stops and all its text can
 *   be scrolled. Pin hotkey: the newest card stays until pressed again.
 */
export function ToastApp() {
  const [items, setItems] = useState<Item[]>([]);
  const [corner, setCorner] = useState<ToastCorner>("top-right");
  const [follow, setFollow] = useState(false);
  const [hover, setHover] = useState(false);
  const timers = useRef(new Map<number, number>());
  const hadItems = useRef(false);
  const lastId = useRef(0);
  const itemsRef = useRef<Item[]>([]);
  itemsRef.current = items;
  const hoverRef = useRef(false);
  const rootRef = useRef<HTMLDivElement>(null);

  const stopTimer = (id: number) => {
    const tm = timers.current.get(id);
    if (tm) window.clearTimeout(tm);
    timers.current.delete(id);
  };

  const remove = (id: number) => {
    stopTimer(id);
    setItems((list) => list.map((i) => (i.toast.id === id ? { ...i, leaving: true } : i)));
    window.setTimeout(() => setItems((list) => list.filter((i) => i.toast.id !== id)), EXIT_MS);
  };

  const startTimer = (id: number, ms: number) => {
    stopTimer(id);
    timers.current.set(id, window.setTimeout(() => remove(id), ms));
  };

  /** Stop every running timer (cursor over a card), keeping the time left. */
  const holdAll = () => {
    const now = Date.now();
    setItems((list) =>
      list.map((i) => {
        if (i.leaving || i.pinned || !timers.current.has(i.toast.id)) return i;
        stopTimer(i.toast.id);
        return { ...i, remaining: Math.max(0, i.remaining - (now - i.startedAt)), startedAt: now };
      }),
    );
  };

  /** Restart timers that were held, with at least RESUME_MIN_MS left. */
  const resumeAll = () => {
    const now = Date.now();
    setItems((list) =>
      list.map((i) => {
        if (i.leaving || i.pinned || timers.current.has(i.toast.id)) return i;
        const remaining = Math.max(i.remaining, RESUME_MIN_MS);
        startTimer(i.toast.id, remaining);
        return { ...i, remaining, startedAt: now, run: i.run + 1 };
      }),
    );
  };

  useEffect(() => {
    const win = getCurrentWebviewWindow();
    const unShow = win.listen<ToastPayload>("toast:show", (ev) => {
      const toast = ev.payload;
      lastId.current = Math.max(lastId.current, toast.id);
      setCorner(toast.corner);
      setFollow(toast.follow);
      const visible = itemsRef.current.filter((i) => !i.leaving);

      if (toast.kind === "pending") {
        // Something readable on screen: just mark it; else a "translating" card.
        const shown = visible.find((i) => i.toast.kind !== "pending");
        if (shown) {
          setItems((list) => list.map((i) => (i === shown ? { ...i, toast: { ...i.toast, busy: true } } : i)));
          return;
        }
        if (visible.some((i) => i.toast.kind === "pending")) return;
      }

      // The newest replaces everything not pinned, at once.
      for (const i of visible) if (!i.pinned) remove(i.toast.id);
      const pinned = visible.filter((i) => i.pinned);
      while (pinned.length + 1 > MAX_STACK) {
        const old = pinned.pop();
        if (old) remove(old.toast.id);
      }
      const now = Date.now();
      setItems((list) => [{ toast, leaving: false, pinned: false, remaining: toast.durationMs, startedAt: now, run: 0 }, ...list]);
      if (hoverRef.current) return; // held until the cursor leaves
      startTimer(toast.id, toast.durationMs);
    });

    // The last copy needed no translation: drop the mark / the "translating" card.
    const unClearPending = win.listen("toast:clear-pending", () => {
      for (const i of itemsRef.current) if (i.toast.kind === "pending" && !i.leaving) remove(i.toast.id);
      setItems((list) => list.map((i) => (i.toast.busy ? { ...i, toast: { ...i.toast, busy: false } } : i)));
    });

    const unHover = win.listen<boolean>("toast:hover", (ev) => {
      hoverRef.current = ev.payload;
      setHover(ev.payload);
      if (ev.payload) holdAll();
      else resumeAll();
    });

    // Pin hotkey: pin the newest readable card, or unpin when one is pinned.
    const unPin = win.listen("toast:pin", () => {
      const list = itemsRef.current.filter((i) => !i.leaving);
      const pinned = list.find((i) => i.pinned);
      const now = Date.now();
      if (pinned) {
        const remaining = Math.max(pinned.remaining, RESUME_MIN_MS);
        setItems((all) =>
          all.map((i) => (i === pinned ? { ...i, pinned: false, remaining, startedAt: now, run: i.run + 1 } : i)),
        );
        if (!hoverRef.current) startTimer(pinned.toast.id, remaining);
        return;
      }
      const target = list.find((i) => i.toast.kind !== "pending");
      if (!target) return;
      stopTimer(target.toast.id);
      const left = Math.max(0, target.remaining - (now - target.startedAt));
      setItems((all) => all.map((i) => (i === target ? { ...i, pinned: true, remaining: left, startedAt: now } : i)));
    });

    // "Clear RAM data": drop every visible text right away (backend hides the window).
    const unClear = win.listen("toast:clear", () => {
      for (const tm of timers.current.values()) window.clearTimeout(tm);
      timers.current.clear();
      hadItems.current = false;
      hoverRef.current = false;
      setHover(false);
      setItems([]);
    });
    return () => {
      for (const u of [unShow, unClearPending, unHover, unPin, unClear]) void u.then((f) => f());
    };
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, []);

  // Tell the backend where the cards are (cursor-over-card checks, follow size).
  useLayoutEffect(() => {
    const root = rootRef.current;
    if (!root) return;
    const report = () => {
      const cards = Array.from(root.querySelectorAll<HTMLElement>(".toast:not(.toast--leaving)")).map((el) => {
        const r = el.getBoundingClientRect();
        return { x: r.left, y: r.top, w: r.width, h: r.height };
      });
      void ipc.toastLayout(cards, itemsRef.current.some((i) => i.pinned && !i.leaving));
    };
    report();
    const ro = new ResizeObserver(report);
    for (const el of root.querySelectorAll(".toast")) ro.observe(el);
    return () => ro.disconnect();
  }, [items, hover]);

  // Hide the (transparent) window once nothing is shown. The newest id seen lets
  // the backend ignore this call if a newer toast is already on its way.
  useEffect(() => {
    if (items.length > 0) {
      hadItems.current = true;
    } else if (hadItems.current) {
      hadItems.current = false;
      hoverRef.current = false;
      setHover(false);
      void ipc.toastIdle(lastId.current);
    }
  }, [items.length]);

  const right = !follow && corner.endsWith("right");
  const bottom = !follow && corner.startsWith("bottom");
  const cls = `toast-root ${right ? "toast-root--right" : "toast-root--left"}${bottom ? " toast-root--bottom" : ""}`;

  return (
    <div className={cls} ref={rootRef}>
      {items.map((i) => (
        <ToastCard key={i.toast.id} item={i} open={hover || i.pinned} />
      ))}
    </div>
  );
}
