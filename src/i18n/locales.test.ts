import { describe, expect, it } from "vitest";
import { APP_LANGUAGES, effectiveLanguage, resolveLanguage } from ".";

type Tree = { [key: string]: string | Tree };

const files = import.meta.glob<{ default: Tree }>("./locales/*.json", { eager: true });
const locales = Object.fromEntries(
  Object.entries(files).map(([path, file]) => [path.replace(/^.*\/([\w-]+)\.json$/, "$1"), file.default]),
);

/** Flattens to "a.b.c" keys. */
function flatten(tree: Tree, prefix = ""): Record<string, string> {
  return Object.entries(tree).reduce<Record<string, string>>((out, [key, value]) => {
    const path = prefix ? `${prefix}.${key}` : key;
    return typeof value === "string" ? { ...out, [path]: value } : { ...out, ...flatten(value, path) };
  }, {});
}

const PLURAL = /_(zero|one|two|few|many|other)$/;

/** Keys without the plural suffix, with what each text needs: `{{variables}}` and `<tags>`. */
function shape(tree: Tree): Record<string, string[]> {
  const out: Record<string, Set<string>> = {};
  for (const [key, text] of Object.entries(flatten(tree))) {
    const base = key.replace(PLURAL, "");
    out[base] ??= new Set();
    for (const [token] of text.matchAll(/\{\{\s*\w+\s*\}\}|<\/?\w+>/g)) out[base].add(token.replace(/\s/g, ""));
  }
  // `count` may be missing from a singular ("one item"), so it is not compared.
  return Object.fromEntries(
    Object.entries(out).map(([key, tokens]) => [key, [...tokens].filter((t) => t !== "{{count}}").sort()]),
  );
}

describe("Translations", () => {
  const english = shape(locales.en);

  it.each(Object.keys(locales).filter((code) => code !== "en"))(
    "%s has the same keys, variables and tags as English",
    (code) => {
      expect(shape(locales[code])).toEqual(english);
    },
  );

  it.each(Object.keys(locales))("%s has the plural forms its language needs", (code) => {
    const keys = Object.keys(flatten(locales[code]));
    const plurals = new Set(keys.filter((k) => PLURAL.test(k)).map((k) => k.replace(PLURAL, "")));
    // "many" in Spanish, French… only applies to numbers such as a million: not needed here.
    const needed = new Intl.PluralRules(code).resolvedOptions().pluralCategories.filter((c) => c !== "many");
    for (const base of plurals) {
      for (const category of needed) expect(keys).toContain(`${base}_${category}`);
    }
  });

  it("lists every language with its own name, English first", () => {
    expect(APP_LANGUAGES[0]).toEqual({ code: "en", name: "English" });
    expect(APP_LANGUAGES).toContainEqual({ code: "es", name: "Español" });
    expect(APP_LANGUAGES).toContainEqual({ code: "ca", name: "Català" });
  });

  it("picks the first supported language, or English", () => {
    expect(resolveLanguage(["ca-ES", "es-ES", "en-US"])).toBe("ca");
    expect(resolveLanguage(["eu-ES", "es-ES", "en-US"])).toBe("es");
    expect(resolveLanguage(["de_DE"])).toBe("en");
    expect(resolveLanguage([])).toBe("en");
    expect(effectiveLanguage("", "es")).toBe("es");
    expect(effectiveLanguage("en", "es")).toBe("en");
    expect(effectiveLanguage("xx", "es")).toBe("es");
  });
});
