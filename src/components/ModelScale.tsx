/**
 * What the Models view's grades and speed mean (D40): the grade chip and the speed bars
 * of a model row, each with its meaning in a `Tooltip`, and the "How models are graded"
 * legend next to the view's title. The grades are rough estimates from the results
 * published for each model, and the speed is for a Mac with Apple Silicon (`SPEECH_MODELS`
 * in `src-tauri/src/models.rs`), so the texts say so and give no percentages or seconds.
 *
 * Modeled on Handy's `GradeTip`, `SpeedTip` and `Legend` (https://github.com/cjpais/Handy,
 * MIT License, Copyright (c) 2025 CJ Pais).
 */
import { CircleQuestionMark } from "lucide-react";
import { useEffect, useId, useRef, useState } from "react";
import { useTranslation } from "react-i18next";
import { languageName } from "../format";
import { Tooltip } from "./Tooltip";

/** The letters the scale explains. A grade is one of them, maybe with a plus or a minus ("B+"). */
const LETTERS = ["A", "B", "C", "D"] as const;
type Letter = (typeof LETTERS)[number];

const MEANINGS = {
  A: "modelScale.grades.A",
  B: "modelScale.grades.B",
  C: "modelScale.grades.C",
  D: "modelScale.grades.D",
} as const;

/** The catalog's speed, from 1 (slow) to 4 (very fast). */
type Level = 1 | 2 | 3 | 4;

const SPEEDS = {
  1: { name: "modelScale.speeds.slow.name", meaning: "modelScale.speeds.slow.meaning" },
  2: { name: "modelScale.speeds.moderate.name", meaning: "modelScale.speeds.moderate.meaning" },
  3: { name: "modelScale.speeds.fast.name", meaning: "modelScale.speeds.fast.meaning" },
  4: { name: "modelScale.speeds.veryFast.name", meaning: "modelScale.speeds.veryFast.meaning" },
} as const;

/** The letter a grade belongs to ("B+" gives "B"), or null for "—", "✓" or anything else. */
function gradeLetter(grade: string): Letter | null {
  return LETTERS.find((letter) => grade.startsWith(letter)) ?? null;
}

/** A catalog speed as a level of the scale, 1 to 4. */
function speedLevel(speed: number): Level {
  return Math.min(4, Math.max(1, Math.round(speed))) as Level;
}

/**
 * A model's grade for one language: a letter, "—" (the model does not know the language)
 * or "✓" (it knows it, but it is not graded in it), with its meaning on hover or focus.
 * A grade the scale does not have ("E") is shown as it is, with only the estimate sentence.
 */
export function GradeChip({ language, grade }: { language: string; grade: string }) {
  const { t } = useTranslation();
  const letter = gradeLetter(grade);
  const label = t("models.grade", {
    language: languageName(language),
    grade: grade === "—" ? t("models.unknownLanguage") : grade === "✓" ? t("modelScale.known") : grade,
  });
  const meaning = letter
    ? t(MEANINGS[letter])
    : grade === "✓"
      ? t("modelScale.grades.known")
      : grade === "—"
        ? t("modelScale.grades.none")
        : t("modelScale.estimate");
  return (
    <Tooltip title={label} text={meaning} note={letter ? t("modelScale.estimate") : undefined}>
      <span className={grade === "—" ? "grade none" : "grade"} tabIndex={0} role="img" aria-label={label}>
        <small>{language.toUpperCase()}</small>
        {grade}
      </span>
    </Tooltip>
  );
}

/** A model's speed as four bars, with what its level means on hover or focus. */
export function SpeedBars({ speed, cpuOnly }: { speed: number; cpuOnly: boolean }) {
  const { t } = useTranslation();
  const level = speedLevel(speed);
  const label = t("modelScale.speedLabel", { name: t(SPEEDS[level].name) });
  return (
    <Tooltip
      title={label}
      text={t(SPEEDS[level].meaning)}
      note={t(cpuOnly ? "modelScale.speedCpu" : "modelScale.speedMac")}
    >
      <span className="speed" tabIndex={0} role="img" aria-label={label}>
        <Bars level={level} />
      </span>
    </Tooltip>
  );
}

/** Four bars, filled up to `level`. */
function Bars({ level }: { level: Level }) {
  return (
    <>
      {([1, 2, 3, 4] as const).map((n) => (
        <i key={n} className={n <= level ? "on" : ""} />
      ))}
    </>
  );
}

/**
 * The "?" next to the Models title: opens the whole scale, every letter and every speed
 * level. Escape closes it and gives the focus back to the "?"; a click outside it, or
 * Tab out of it, closes it too.
 */
export function ModelScaleLegend() {
  const { t } = useTranslation();
  const [open, setOpen] = useState(false);
  const box = useRef<HTMLDivElement>(null);
  const button = useRef<HTMLButtonElement>(null);
  const panel = useRef<HTMLDivElement>(null);
  const panelId = useId();

  useEffect(() => {
    if (!open) return;
    // Without scrolling the view, which would take the title and the "?" out of sight.
    panel.current?.focus({ preventScroll: true });
    function onPointerDown(e: PointerEvent) {
      if (!box.current?.contains(e.target as Node)) setOpen(false);
    }
    function onKeyDown(e: KeyboardEvent) {
      if (e.key !== "Escape") return;
      setOpen(false);
      button.current?.focus();
    }
    document.addEventListener("pointerdown", onPointerDown, true);
    document.addEventListener("keydown", onKeyDown);
    return () => {
      document.removeEventListener("pointerdown", onPointerDown, true);
      document.removeEventListener("keydown", onKeyDown);
    };
  }, [open]);

  return (
    <div
      ref={box}
      className="scale-legend"
      onBlur={(e) => {
        // The focus went to something outside (Tab). A click outside is handled on pointerdown.
        if (e.relatedTarget && !box.current?.contains(e.relatedTarget)) setOpen(false);
      }}
    >
      <button
        ref={button}
        type="button"
        className="icon-button legend-button"
        aria-label={t("modelScale.open")}
        aria-expanded={open}
        aria-controls={open ? panelId : undefined}
        onClick={() => setOpen((o) => !o)}
      >
        <CircleQuestionMark size={16} aria-hidden />
      </button>
      {open && (
        <div
          ref={panel}
          id={panelId}
          role="dialog"
          aria-label={t("modelScale.open")}
          tabIndex={-1}
          className="scale-legend-panel"
        >
          <h3>{t("modelScale.gradesTitle")}</h3>
          <p className="help">{t("modelScale.gradesAbout")}</p>
          <ul className="scale-list">
            {LETTERS.map((letter) => (
              <li key={letter}>
                <span className="grade">{letter}</span>
                <span>{t(MEANINGS[letter])}</span>
              </li>
            ))}
            <li>
              <span className="grade">✓</span>
              <span>{t("modelScale.grades.known")}</span>
            </li>
            <li>
              <span className="grade none">—</span>
              <span>{t("modelScale.grades.none")}</span>
            </li>
          </ul>
          <h3>{t("modelScale.speedTitle")}</h3>
          <p className="help">{t("modelScale.speedAbout")}</p>
          <ul className="scale-list">
            {([4, 3, 2, 1] as const).map((level) => (
              <li key={level}>
                <span className="speed" aria-hidden>
                  <Bars level={level} />
                </span>
                <span>
                  <strong>{t(SPEEDS[level].name)}</strong> {t(SPEEDS[level].meaning)}
                </span>
              </li>
            ))}
          </ul>
        </div>
      )}
    </div>
  );
}
