import { useTranslation } from "react-i18next";
import type { Settings } from "../../types";
import { DetectionSettings } from "../settings/DetectionSettings";

export function DetectionStep({
  settings,
  onUpdate,
}: {
  settings: Settings;
  onUpdate: (patch: Partial<Settings>) => void;
}) {
  const { t } = useTranslation();
  return (
    <>
      <p className="help">{t("setup.detection.body")}</p>
      <DetectionSettings settings={settings} onUpdate={onUpdate} />
    </>
  );
}
