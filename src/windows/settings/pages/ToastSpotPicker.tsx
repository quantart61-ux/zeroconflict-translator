import { useEffect, useRef, useState } from "react";
import type { KeyboardEvent, PointerEvent } from "react";
import type { ToastPoint } from "../../../lib/types";

/** Card size on the mini screen, in percent (about a 380 px toast on 1920 px). */
const CARD_W = 22;
const CARD_H = 11;
const STEP = 2;

const clamp = (v: number) => Math.min(100, Math.max(0, Math.round(v)));

/**
 * A small picture of the screen: click or drag to the game's chat box and the
 * translation card is shown there. Mirrors `toast_placement_at`: the card's
 * nearest corner sits on the spot and the card stays on screen.
 */
export function ToastSpotPicker({ value, label, onCommit }: {
  value: ToastPoint; label: string; onCommit: (p: ToastPoint) => void;
}) {
  const [point, setPoint] = useState(value);
  const dragging = useRef(false);
  const boxRef = useRef<HTMLDivElement>(null);
  useEffect(() => setPoint(value), [value]);

  const fromEvent = (e: PointerEvent<HTMLDivElement>): ToastPoint => {
    const r = boxRef.current!.getBoundingClientRect();
    return { x_pct: clamp(((e.clientX - r.left) / r.width) * 100), y_pct: clamp(((e.clientY - r.top) / r.height) * 100) };
  };

  const onKey = (e: KeyboardEvent<HTMLDivElement>) => {
    const d: Record<string, [number, number]> = {
      ArrowLeft: [-STEP, 0], ArrowRight: [STEP, 0], ArrowUp: [0, -STEP], ArrowDown: [0, STEP],
    };
    const m = d[e.key];
    if (!m) return;
    e.preventDefault();
    const next = { x_pct: clamp(point.x_pct + m[0]), y_pct: clamp(point.y_pct + m[1]) };
    setPoint(next);
    onCommit(next);
  };

  const right = point.x_pct >= 50;
  const bottom = point.y_pct >= 50;
  const left = Math.min(100 - CARD_W, Math.max(0, right ? point.x_pct - CARD_W : point.x_pct));
  const top = Math.min(100 - CARD_H, Math.max(0, bottom ? point.y_pct - CARD_H : point.y_pct));

  return (
    <div
      ref={boxRef}
      className="spot-map"
      role="slider"
      tabIndex={0}
      aria-label={label}
      aria-valuetext={`${point.x_pct}%, ${point.y_pct}%`}
      onKeyDown={onKey}
      onPointerDown={(e) => {
        dragging.current = true;
        e.currentTarget.setPointerCapture(e.pointerId);
        setPoint(fromEvent(e));
      }}
      onPointerMove={(e) => dragging.current && setPoint(fromEvent(e))}
      onPointerUp={(e) => {
        if (!dragging.current) return;
        dragging.current = false;
        const p = fromEvent(e);
        setPoint(p);
        onCommit(p);
      }}
    >
      <div className="spot-map__card" style={{ left: `${left}%`, top: `${top}%`, width: `${CARD_W}%`, height: `${CARD_H}%` }} />
      <div className="spot-map__dot" style={{ left: `${point.x_pct}%`, top: `${point.y_pct}%` }} />
    </div>
  );
}
