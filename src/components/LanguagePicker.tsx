import { type KeyboardEvent, useEffect, useRef, useState } from "react";
import { useTranslation } from "react-i18next";
import { languageLabel, languageName, languageNameIn, sortLanguages } from "../format";

/** Lower case and without accents ("Català" → "catala"), to compare what people type. */
function plain(text: string): string {
  return text.normalize("NFD").replace(/\p{M}/gu, "").toLowerCase();
}

/** What people type that the system's names miss (D91): whisper.cpp's English names where they
 * differ ("Bengali" for "Bangla") or where Chromium has none (Tibetan, Bashkir), and the usual
 * name in Spanish, Catalan or English where the system has another ("Holandés" for
 * "Neerlandés"). The start of a name finds it, so "Castellano" is also "castellà", and
 * "Valenciano" is "valencià" and "Valencian". Not here, to keep it short: varieties of a
 * language (Flemish) and other spellings of a name. */
const ALIASES: Record<string, string[]> = {
  az: ["Azeri"],
  ba: ["Bashkir"],
  be: ["Bielorús"],
  bn: ["Bengali"],
  bo: ["Tibetano"],
  ca: ["Valenciano"],
  es: ["Castellano"],
  eu: ["Euskera", "Vasco"],
  fa: ["Farsi"],
  fi: ["Finlandés"],
  lo: ["Laosiano"],
  my: ["Myanmar"],
  nl: ["Holandés"],
  sl: ["Slovene"],
  th: ["Tailandés"],
  tl: ["Tagalog"],
  zh: ["Mandarin"],
};

/**
 * The languages among `codes` that match `query`, ignoring case and accents: by their own
 * name, their name in `uiLanguage` or in English, their code, or an alias. An exact match
 * comes first, then the names that start with the query, then the ones that contain it;
 * within each, the order of `codes`. A start before a middle, as Handy's `searchLanguages`
 * does (MIT).
 */
export function searchLanguages(query: string, codes: string[], uiLanguage: string): string[] {
  const q = plain(query.trim());
  if (!q) return codes;
  const found: { code: string; rank: number }[] = [];
  for (const code of codes) {
    const names = [
      languageName(code),
      languageNameIn(code, uiLanguage),
      languageNameIn(code, "en"),
      code,
      ...(ALIASES[code] ?? []),
    ].map(plain);
    const rank = names.includes(q) ? 0 : names.some((n) => n.startsWith(q)) ? 1 : names.some((n) => n.includes(q)) ? 2 : -1;
    if (rank >= 0) found.push({ code, rank });
  }
  return found.sort((a, b) => a.rank - b.rank).map((f) => f.code);
}

type Props = {
  /** The search field's id, for the label. */
  id: string;
  label: string;
  /** The languages chosen, by code, in the order they were added. */
  value: string[];
  onChange: (codes: string[]) => void;
  /** The languages that can be chosen, by code, in the order the list shows them. */
  options: string[];
  /** The last language cannot be removed: its chip has no × and Backspace leaves it. */
  keepOne?: boolean;
  help?: string;
};

/**
 * Languages chosen from a list (D40): the chosen ones as chips with ×, then a search field
 * that opens the list of the others and filters it as you type. The arrow keys move through
 * the list (opening it, and wrapping around), Enter or a click adds, Escape closes it and a
 * second Escape clears the text, and Backspace in the empty field removes the last language.
 * After a chip's ×, the focus goes to the field.
 * The ARIA combobox pattern, with a listbox.
 */
export function LanguagePicker({ id, label, value, onChange, options, keepOne = false, help }: Props) {
  const { t, i18n } = useTranslation();
  const [query, setQuery] = useState("");
  const [open, setOpen] = useState(false);
  const [active, setActive] = useState<string | null>(null);

  const available = options.filter((code) => !value.includes(code));
  const matches = searchLanguages(query, available, i18n.language);
  const expanded = open && matches.length > 0;
  const highlighted = expanded && active !== null && matches.includes(active) ? active : null;
  const removable = !keepOne || value.length > 1;
  const input = useRef<HTMLInputElement>(null);
  const listId = `${id}-options`;
  const optionId = (code: string) => `${id}-option-${code}`;

  useEffect(() => {
    // jsdom has no scrollIntoView.
    if (highlighted) document.getElementById(optionId(highlighted))?.scrollIntoView?.({ block: "nearest" });
  }, [highlighted]);

  // Where the mouse last was in the window, for the options' `onMouseMove`.
  const mouse = useRef<{ x: number; y: number } | null>(null);
  useEffect(() => {
    const track = (e: MouseEvent) => {
      mouse.current = { x: e.clientX, y: e.clientY };
    };
    document.addEventListener("mousemove", track);
    return () => document.removeEventListener("mousemove", track);
  }, []);

  /** The highlight follows the mouse only when it moves: with the mouse at rest, the browser
   * also sends its events when the list opens or scrolls under it, and the option there would
   * take the highlight from the keyboard. */
  function point(e: { clientX: number; clientY: number }, code: string) {
    const last = mouse.current;
    if (last && (last.x !== e.clientX || last.y !== e.clientY)) setActive(code);
  }

  function close() {
    setOpen(false);
    setActive(null);
  }

  function add(code: string) {
    onChange([...value, code]);
    setQuery("");
    close();
  }

  /** The × goes away with its language, and a focus on it would be lost: the field takes it,
   * without opening the list. With the mouse too, since browsers differ in whether a clicked
   * button has the focus. */
  function remove(code: string) {
    onChange(value.filter((c) => c !== code));
    input.current?.focus();
  }

  function move(step: 1 | -1) {
    if (!matches.length) return;
    const index = highlighted ? matches.indexOf(highlighted) : -1;
    const next = index < 0 ? (step === 1 ? 0 : matches.length - 1) : (index + step + matches.length) % matches.length;
    setOpen(true);
    setActive(matches[next]);
  }

  function onKeyDown(e: KeyboardEvent<HTMLInputElement>) {
    // An accent or an input method still composing a character: its Enter is not ours.
    if (e.nativeEvent.isComposing || e.nativeEvent.keyCode === 229) return;
    if (e.key === "ArrowDown" || e.key === "ArrowUp") {
      e.preventDefault();
      move(e.key === "ArrowDown" ? 1 : -1);
    } else if (e.key === "Enter") {
      e.preventDefault();
      if (highlighted) add(highlighted);
    } else if (e.key === "Escape") {
      if (open) close();
      else setQuery("");
    } else if (e.key === "Backspace" && !query && value.length && removable) {
      onChange(value.slice(0, -1));
    }
  }

  return (
    <div className="field">
      <label className="field-label" htmlFor={id}>
        {label}
      </label>
      <div className="language-picker">
        <div className="chips-input">
          {value.map((code) => (
            <span key={code} className="chip">
              {languageName(code)}
              {removable && (
                <button
                  type="button"
                  aria-label={t("common.removeItem", { item: languageName(code) })}
                  onClick={() => remove(code)}
                >
                  ×
                </button>
              )}
            </span>
          ))}
          <input
            ref={input}
            id={id}
            role="combobox"
            aria-autocomplete="list"
            aria-expanded={expanded}
            aria-controls={listId}
            aria-activedescendant={highlighted ? optionId(highlighted) : undefined}
            autoComplete="off"
            spellCheck={false}
            value={query}
            placeholder={value.length ? t("common.add") : t("languagePicker.placeholder")}
            onChange={(e) => {
              const text = e.target.value;
              setQuery(text);
              setOpen(true);
              setActive(text.trim() ? (searchLanguages(text, available, i18n.language)[0] ?? null) : null);
            }}
            onClick={() => setOpen(true)}
            onKeyDown={onKeyDown}
            onBlur={() => {
              close();
              setQuery("");
            }}
          />
        </div>
        {/* A click on an option must not take the focus from the field: WebKit does not focus
            what is clicked, so the blur would close the list before the click lands. */}
        <ul
          id={listId}
          role="listbox"
          aria-label={t("languagePicker.list")}
          className="language-options"
          hidden={!expanded}
          onMouseDown={(e) => e.preventDefault()}
        >
          {expanded &&
            matches.map((code) => {
              const own = languageName(code);
              const inApp = languageNameIn(code, i18n.language);
              return (
                <li
                  key={code}
                  id={optionId(code)}
                  role="option"
                  aria-selected={code === highlighted}
                  className={code === highlighted ? "active" : undefined}
                  onMouseMove={(e) => point(e, code)}
                  onClick={() => add(code)}
                >
                  {/* Without a name of its own, it shows the one in the app language, as the page. */}
                  <span lang={own === inApp ? undefined : code}>{own}</span>
                  {plain(inApp) !== plain(own) && <small>{inApp}</small>}
                </li>
              );
            })}
        </ul>
        {/* Always there: a screen reader announces the text put into a live region, and may
            miss a region that appears with its text. */}
        <div role="status">
          {open && query.trim() !== "" && matches.length === 0 && (
            <p className="language-options empty">{t("languagePicker.noMatch")}</p>
          )}
        </div>
      </div>
      {help && <span className="help">{help}</span>}
    </div>
  );
}

/**
 * The `<option>`s of a transcription-language list (D91): the user's languages first, in
 * their order, then the others in alphabetical order, each group under its title.
 */
export function LanguageSelectOptions({ codes, mine }: { codes: string[]; mine: string[] }) {
  const { t } = useTranslation();
  const yours = mine.filter((code) => codes.includes(code));
  const others = sortLanguages(codes.filter((code) => !yours.includes(code)));
  const option = (code: string) => (
    <option key={code} value={code}>
      {languageLabel(code)}
    </option>
  );
  if (!yours.length) return <>{others.map(option)}</>;
  return (
    <>
      <optgroup label={t("languagePicker.yours")}>{yours.map(option)}</optgroup>
      {others.length > 0 && <optgroup label={t("languagePicker.others")}>{others.map(option)}</optgroup>}
    </>
  );
}
