// Reads the parts of a workflow file that the tests check, line by line: no YAML library.
// It covers what .github/workflows/ uses: block mappings and lists, one-line values, and
// `>-` and `|` blocks. Comments and blank lines are skipped.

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

/** The whole file's lines. */
export function file(content) {
  return content.split("\n");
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
