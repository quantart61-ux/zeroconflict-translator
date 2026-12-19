import { useEffect, useRef } from "react";
import { Gamepad2, Languages, ShieldCheck, TriangleExclamationPoint } from "lucide-react";
import { Button } from "../../components/Button";
import type { TFunction } from "../../i18n";

interface Props {
  t: TFunction;
  onAccept: () => void;
  busy: boolean;
}

const ITEMS = [
  { key: "b1", icon: Gamepad2 },
  { key: "b2", icon: ShieldCheck },
  { key: "b3", icon: Languages },
  { key: "b4", icon: TriangleExclamationPoint },
] as const;

/** First-run notice: shown once, single primary action. */
export function DisclaimerModal({ t, onAccept, busy }: Props) {
  const btnRef = useRef<HTMLButtonElement>(null);
  useEffect(() => btnRef.current?.focus(), []);

  return (
    <div className="modal-backdrop">
      <div className="modal" role="dialog" aria-modal="true" aria-labelledby="disclaimer-title">
        <h2 id="disclaimer-title" className="modal__title">
          {t("disclaimer.title")}
        </h2>
        <ul className="modal__list">
          {ITEMS.map(({ key, icon: Icon }) => (
            <li key={key}>
              <span className="modal__icon" aria-hidden>
                <Icon size={16} strokeWidth={1.5} />
              </span>
              <div>
                <div className="modal__item-title">{t(`disclaimer.${key}Title`)}</div>
                <div className="modal__item-text">{t(`disclaimer.${key}`)}</div>
              </div>
            </li>
          ))}
        </ul>
        <Button ref={btnRef} variant="primary" className="modal__cta" onClick={onAccept} disabled={busy}>
          {t("disclaimer.accept")}
        </Button>
      </div>
    </div>
  );
}
