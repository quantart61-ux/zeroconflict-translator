import { useCallback, useMemo, useRef } from "react";
import type { KeyboardEvent } from "react";

/** After `compositionend`, some IMEs (notably Korean in Chromium) deliver the same
 *  Enter press again as a normal keydown. Ignore keys within this window. */
const POST_COMPOSITION_MS = 120;

/**
 * IME safety for Vietnamese (Telex/VNI), Pinyin and Hangul input:
 * Enter/Tab/Esc that confirm or cancel a composition must never submit or close.
 */
export function useImeGuard() {
  const composing = useRef(false);
  const lastEnd = useRef(0);

  const onCompositionStart = useCallback(() => {
    composing.current = true;
  }, []);

  const onCompositionEnd = useCallback(() => {
    composing.current = false;
    lastEnd.current = performance.now();
  }, []);

  const isImeKey = useCallback((e: KeyboardEvent<HTMLInputElement>) => {
    return (
      composing.current ||
      e.nativeEvent.isComposing ||
      e.keyCode === 229 ||
      performance.now() - lastEnd.current < POST_COMPOSITION_MS
    );
  }, []);

  return useMemo(
    () => ({ onCompositionStart, onCompositionEnd, isImeKey }),
    [onCompositionStart, onCompositionEnd, isImeKey],
  );
}
