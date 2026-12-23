// Reads the parts of a workflow file that the tests check, line by line: no YAML library.
// It covers what .github/workflows/ uses: block mappings and lists, one-line values, and
// `>-` and `|` blocks. Comments and blank lines are skipped. `unreadable` finds the lines
// written any other way, which the functions here would misread or not see.

const indentOf = (line) => line.search(/\S/);
const meaningful = (line) => line.trim() && !line.trim().startsWith("#");

/** The lines nested under lines[i]: those after it that are blank or indented deeper. */
function nested(lines, i) {
  const base = indentOf(lines[i]);
  const out = [];
  for (let j = i + 1; j < lines.length; j++) {
    if (lines[j].trim() && indentOf(lines[j]) <= base) break;
    out.push(lines[j]);
  }
  return out;
}

/** A key among the first-level keys of `lines`: its one-line value and the lines under it. */
export function entry(lines, key) {
  const keys = lines.filter(meaningful);
  if (!keys.length) return null;
  const top = Math.min(...keys.map(indentOf));
  const i = lines.findIndex((line) => indentOf(line) === top && line.trimStart().startsWith(`${key}:`) && meaningful(line));
  if (i < 0) return null;
  return { value: lines[i].trimStart().slice(key.length + 1).trim(), lines: nested(lines, i) };
}

/** A one-line value, or a `>-` block folded into one line, or a `|` block as lines joined with "\n". */
export function text(lines, key) {
  const found = entry(lines, key);
  if (!found) return null;
  const body = found.lines.filter((line) => line.trim()).map((line) => line.trim());
  if (found.value === ">-" || found.value === ">") return body.join(" ");
  if (found.value === "|" || found.value === "|-") return body.join("\n");
  return found.value;
}

/** A block mapping of one-line values, as an object (`key: value` → { key: "value" }). */
export function mapping(lines, key) {
  const found = key === undefined ? { lines } : entry(lines, key);
  if (!found) return null;
  const pairs = found.lines.filter(meaningful).map((line) => line.trim().match(/^([\w-]+):\s*(.*)$/));
  return Object.fromEntries(pairs.filter(Boolean).map((m) => [m[1], m[2]]));
}

// Characters that YAML takes for a line break, or skips, and `split("\n")` does not.
const ODD_CHARACTER = /[^\P{Cc}\n]|[\u2028\u2029\uFEFF]/u;

/** The whole file's lines. Throws on a character that would make them others for GitHub. */
export function file(content) {
  const odd = content.match(ODD_CHARACTER);
  if (odd) throw new Error(`The workflow has the character U+${odd[0].codePointAt(0).toString(16).toUpperCase().padStart(4, "0")}`);
  return content.split("\n");
}

// The values `unreadable` accepts, with a comment after them or not: plain text (it cannot
// start with a character that means something else in YAML), quoted text without escapes
// (`"\x24{{"` is an expression), a list of those, `{}`, and the start of a block.
const PLAIN = "(?:[^\\s,[\\]{}#&*!|>'\"%@`?:-]|-(?=[^\\s-]))(?:(?!:(?:\\s|$)|\\s#).)*";
const QUOTED = `'(?:[^']|'')*'|"[^"\\\\]*"`;
const ITEM = `(?:${QUOTED}|[^\\s,[\\]{}#&*!|>'"%@\`?:-][^,[\\]{}#:'"]*)`;
const BLOCK = "[|>][+-]?";
const VALUE = `(?:${QUOTED}|\\[ *(?:${ITEM}(?:, *${ITEM})*)?\\]|\\{\\}|${BLOCK}|${PLAIN}) *(?: #.*)?`;
const LINE = new RegExp(`^( *(?:- +)?)(?:([A-Za-z_][\\w-]*):(?: +(?:#.*|(${VALUE})))?|(?<=- +)(${VALUE})) *$`);
const BLOCK_START = new RegExp(`^${BLOCK} *(?:#.*)?$`);

/**
 * The lines that are not written in the one way the functions here read, so a check could
 * pass over what they say: a key in quotes or with a space before its colon, a step or a
 * mapping in braces, an anchor, an alias, a merge or a tag, a quoted text with escapes, a
 * value that goes on in the next line, a list no deeper than its key, a second document...
 * Text in a block is not read.
 */
export function unreadable(content) {
  const bad = [];
  // The column of the last line's key (or dash, in a list of values). In `block` if it
  // starts one: the lines indented deeper are its text. In `value` if it has one: a line
  // indented deeper is more of it. In `empty` if it has none.
  let block = null;
  let value = null;
  let empty = null;
  file(content).forEach((line, i) => {
    const indent = indentOf(line);
    if (indent < 0 || (block !== null && indent > block)) return;
    block = null;
    if (!meaningful(line)) return;
    const [match, before, key, ofKey, ofItem] = line.match(LINE) ?? [];
    if (match === undefined || (value !== null && indent > value) || (indent === empty && before.length > indent)) {
      bad.push(`line ${i + 1}: ${line.trim()}`);
      return;
    }
    const own = key ? before.length : before.trimEnd().length - 1;
    const text = ofKey ?? ofItem;
    if (text && BLOCK_START.test(text)) block = own;
    value = text ? own : null;
    empty = text ? null : own;
  });
  return bad;
}

/** A job's lines. */
export function job(content, name) {
  const found = entry(entry(file(content), "jobs").lines, name);
  if (!found) throw new Error(`No job "${name}"`);
  return found.lines;
}

/** A job's steps, each as its lines, with the item's "- " turned into spaces. */
export function steps(jobLines) {
  const list = entry(jobLines, "steps").lines;
  const dash = Math.min(...list.filter((line) => /^\s*- /.test(line)).map(indentOf));
  const items = [];
  list.forEach((line, i) => {
    if (indentOf(line) === dash && /^\s*- /.test(line)) items.push([line.replace("- ", "  "), ...nested(list, i)]);
  });
  return items;
}

/** The step whose `name:` is `name`. */
export function step(jobLines, name) {
  const found = steps(jobLines).find((lines) => text(lines, "name") === name);
  if (!found) throw new Error(`No step "${name}"`);
  return found;
}
