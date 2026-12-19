import { useEffect, useRef, useState } from "react";
import { getCurrentWebviewWindow } from "@tauri-apps/api/webviewWindow";
import { ipc } from "../../lib/ipc";
import type { ToastCorner, ToastPayload } from "../../lib/types";
import { ToastCard } from "./ToastCard";

const MAX_STACK = 2;
const EXIT_MS = 180;

interface Item {
  toast: ToastPayload;
  leaving: boolean;
}

export function ToastApp() {
  const [items, setItems] = useState<Item[]>([]);
  const [corner, setCorner] = useState<ToastCorner>("top-right");
  const timers = useRef(new Map<number, number>());
  const hadItems = useRef(false);
  const lastId = useRef(0);
  const itemsRef = useRef<Item[]>([]);
  itemsRef.current = items;

  const remove = (id: number) => {
    setItems((list) => list.map((i) => (i.toast.id === id ? { ...i, leaving: true } : i)));
    window.setTimeout(() => setItems((list) => list.filter((i) => i.toast.id !== id)), EXIT_MS);
    const tm = timers.current.get(id);
    if (tm) window.clearTimeout(tm);
    timers.current.delete(id);
  };

  useEffect(() => {
    const win = getCurrentWebviewWindow();
    const unlisten = win.listen<ToastPayload>("toast:show", (ev) => {
      const toast = ev.payload;
      lastId.current = Math.max(lastId.current, toast.id);
      setCorner(toast.corner);
      // Newest pushes the oldest out when more than 2 would be visible.
      const visible = itemsRef.current.filter((i) => !i.leaving);
      if (visible.length + 1 > MAX_STACK) remove(visible[visible.length - 1].toast.id);
      setItems((list) => [{ toast, leaving: false }, ...list]);
      timers.current.set(
        toast.id,
        window.setTimeout(() => remove(toast.id), toast.durationMs),
      );
    });
    // "Clear RAM data": drop every visible text right away (backend hides the window).
    const unlistenClear = win.listen("toast:clear", () => {
      for (const tm of timers.current.values()) window.clearTimeout(tm);
      timers.current.clear();
      hadItems.current = false;
      setItems([]);
    });
    return () => {
      void unlisten.then((f) => f());
      void unlistenClear.then((f) => f());
    };
  }, []);

  // Tell the backend to hide the (transparent) window once nothing is shown. The
  // newest id seen lets it ignore this call if a newer toast is already on its way.
  useEffect(() => {
    if (items.length > 0) {
      hadItems.current = true;
    } else if (hadItems.current) {
      hadItems.current = false;
      void ipc.toastIdle(lastId.current);
    }
  }, [items.length]);

  const right = corner.endsWith("right");
  const bottom = corner.startsWith("bottom");
  const cls = `toast-root ${right ? "toast-root--right" : "toast-root--left"}${bottom ? " toast-root--bottom" : ""}`;

  return (
    <div className={cls}>
      {items.map((i) => (
        <ToastCard key={i.toast.id} toast={i.toast} leaving={i.leaving} />
      ))}
    </div>
  );
}
