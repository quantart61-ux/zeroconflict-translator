import type { TFunction } from "../../../i18n";
import type { Settings, SettingsView } from "../../../lib/types";

export interface PageProps {
  t: TFunction;
  view: SettingsView;
  update: (patch: Partial<Settings>) => Promise<void>;
  apply: (v: SettingsView) => void;
}
