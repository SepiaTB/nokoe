import { useState } from "react";
import { EVENTS } from "../api";
import { speakerLabel } from "../format";
import { usePageVisible, useTauriEvent } from "../hooks";
import type { AudioLevelEvent } from "../types";
import { LevelMeter } from "./LevelMeter";

type Props = {
  /** Whether each meter is live: recording, with that source open. */
  micActive: boolean;
  systemActive: boolean;
  /** The device names, shown on hover. */
  micHint?: string;
  systemHint?: string;
};

/**
 * The microphone and system audio meters of the Recording view. They listen to
 * `audio-level` (10 times a second) themselves, so a level never re-renders the rest of
 * the view and its transcript; and only while the page is visible: Tauri sends an event
 * only to the webviews that listen to it, so a hidden window gets none.
 */
export function LiveLevels({ micActive, systemActive, micHint, systemHint }: Props) {
  const visible = usePageVisible();
  const [levels, setLevels] = useState<AudioLevelEvent>({ mic: 0, system: 0 });
  useTauriEvent<AudioLevelEvent>(EVENTS.audioLevel, setLevels, visible);
  return (
    <div className="meters">
      <LevelMeter label={speakerLabel("mic")} level={levels.mic} active={micActive} hint={micHint} />
      <LevelMeter label={speakerLabel("system")} level={levels.system} active={systemActive} hint={systemHint} />
    </div>
  );
}
