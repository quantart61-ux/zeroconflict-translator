import { useEffect, useState } from "react";
import type { CSSProperties } from "react";

interface Props {
  value: number;
  min: number;
  max: number;
  step: number;
  label: string;
  format?: (v: number) => string;
  /** Called when the user releases the thumb (avoids saving on every pixel). */
  onCommit: (v: number) => void;
}

export function Slider({ value, min, max, step, label, format, onCommit }: Props) {
  const [local, setLocal] = useState(value);
  useEffect(() => setLocal(value), [value]);
  const fill = `${((local - min) / (max - min)) * 100}%`;
  const commit = () => {
    if (local !== value) onCommit(local);
  };
  return (
    <div className="slider">
      <input
        type="range"
        min={min}
        max={max}
        step={step}
        value={local}
        aria-label={label}
        style={{ "--fill": fill } as CSSProperties}
        onChange={(e) => setLocal(Number(e.target.value))}
        onPointerUp={commit}
        onKeyUp={commit}
        onBlur={commit}
      />
      <span className="slider__value">{format ? format(local) : local}</span>
    </div>
  );
}
