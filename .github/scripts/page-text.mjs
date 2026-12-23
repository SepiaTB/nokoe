// Whether an issue's page shows everything its Markdown source says (D90). The maintainer
// reviews a drafted plan on its page; the agent that implements it reads the source, in a
// session with a shell. So every letter and digit of the source, and every character that
// is not ASCII, has to be on the page, in the same order, except the few things named
// here. Anything else is not shown, however it is written: a comment, a link's title or
// address, a definition, an image, a tag, a table's extra cell... The page is GitHub's own
// HTML (`POST /markdown`), which also says what is a code block: `fenced` in markdown.mjs
// does not always agree with it. ASCII punctuation is Markdown's syntax, so it is not
// compared, except the start of a comment.
import { hasInvisibleCharacter } from "./markdown.mjs";

// The elements whose text the page displays as it is. Not here, so refused: a collapsed
// section, an image, a formula or a diagram (drawn from their source), `<rp>`...
const DISPLAYED = new Set(
  "a blockquote br code del div em h1 h2 h3 h4 h5 h6 hr input li markdown-accessiblity-table ol p path pre span strong svg table tbody td th thead tr tt ul".split(" "),
);

// The languages a code block may name: the page does not show the name.
const LANGUAGES =
  "bash c cmd console cpp css diff html ini java javascript js json jsonc jsx kotlin markdown md mjs objc patch plist powershell ps1 python rs ruby rust sh shell sql svg swift text toml ts tsx txt typescript xml yaml yml zsh";

// What the source may have and the page not show as text (the group is the part to skip).
const START = "^[ \\t>*+\\-\\d.)]*";
const UNSHOWN = [
  // A list item's number, which the page counts by itself.
  /^[ \t>*+-]*(\d{1,9})[.)](?=\s|$)/dgm,
  new RegExp(`${START}(?:\`{3,}|~{3,})[ \\t]*(${LANGUAGES.replaceAll(" ", "|")})[ \\t\\r]*$`, "dgim"),
  // A ticked box.
  new RegExp(`${START}\\[(x)\\](?=\\s)`, "dgim"),
  /&(amp|lt|gt|quot|apos|nbsp|#39);/dg,
  /<(br)[ \t]*\/?>/dgi,
];

// A placeholder or a type written as text, like `<this issue>` or `Option<String>`: GitHub
// takes it for a tag it does not know and leaves it out. Without quotes or `=`, so never
// a tag with attributes.
const PLACEHOLDER = /<([A-Za-z][\p{L}\p{N} _.,'#\u2026-]*)>/dgu;

// The words of an address in the repository that only say what kind of page it is.
const KINDS = new Set(["blob", "tree", "commit", "compare", "issues", "pull", "main", "HEAD"]);

// A source with more ways than this to match its page was made to have them: the
// backlog's plans have at most four. The limit keeps the time short.
const MAX_WAYS = 50;

const words = (text) => text.split(/[^\p{L}\p{N}]+/u).filter(Boolean);

/** What GitHub shows as `text` when it shortens it: an issue, a comment or a commit, or its address. */
function shortened(text, address, repository) {
  const issue = text.match(/^([\w.-]+\/[\w.-]+)?#(\d+)( \((?:comment|review)\))?$/);
  if (issue) {
    const [, name = repository, number, part] = issue;
    const comment = (part && address.match(/#(?:issuecomment-|discussion_r|pullrequestreview-)\d+$/)?.[0]) ?? "";
    return [`${name}#${number}`, ...["issues", "pull"].map((kind) => `https://github.com/${name}/${kind}/${number}${comment}`)];
  }
  const commit = text.match(/^(?:([\w.-]+\/[\w.-]+)@)?([0-9a-f]{7,40})$/);
  const hash = address.match(/\/commit\/([0-9a-f]{40})$/)?.[1];
  if (commit && hash?.startsWith(commit[2])) {
    const name = commit[1] ?? repository;
    return [hash, `${name}@${hash}`, `https://github.com/${name}/commit/${hash}`];
  }
  return [];
}

/** Whether a link's text says its address: the same, or a page of the repository with no word that the text lacks. */
function tells(text, address, repository) {
  if (address === text.trim() || shortened(text.trim(), address, repository).includes(address)) return true;
  const home = `https://github.com/${repository}/`;
  if (!address.startsWith(home)) return false;
  const shown = words(text);
  return words(address.slice(home.length)).every((word) => KINDS.has(word) || shown.includes(word));
}

/** What the source may have where the page has a link: its text, what GitHub shortens to it, and an address it tells. */
function linkSources({ text, address }, repository) {
  const sources = [text, ...shortened(text.trim(), address, repository)];
  if (tells(text, address, repository)) sources.push(`${text} ${address}`, address);
  return sources;
}

const NAMED = { amp: "&", lt: "<", gt: ">", quot: '"', apos: "'", nbsp: "\u00A0" };
const decoded = (text) =>
  text.replace(/&(?:(amp|lt|gt|quot|apos|nbsp)|#(\d{1,7})|#x([0-9a-f]{1,6}));/gi, (all, name, decimal, hex) => {
    if (name) return NAMED[name.toLowerCase()];
    const code = decimal ? Number(decimal) : parseInt(hex, 16);
    return code <= 0x10ffff ? String.fromCodePoint(code) : all;
  });

/** The texts GitHub's HTML displays, in order, each link with its address; or `unknown`, the first thing in it that may not be displayed. */
function pageTexts(html) {
  const token = /([^<]+)|<(\/?)([A-Za-z][A-Za-z0-9-]*)((?:[^<>"']|"[^"]*"|'[^']*')*)>/y;
  const texts = [];
  let link = null;
  while (token.lastIndex < html.length) {
    const at = token.lastIndex;
    const match = token.exec(html);
    if (!match) return { unknown: html.slice(at, at + 20) };
    const [, text, closing, name, attributes] = match;
    if (text !== undefined) {
      if (link) link.text += decoded(text);
      else texts.push({ text: decoded(text) });
    } else if (!DISPLAYED.has(name.toLowerCase())) {
      return { unknown: `<${name}>` };
    } else if (name.toLowerCase() === "a") {
      if (link) texts.push(link);
      link = closing ? null : { text: "", address: decoded(attributes.match(/\shref="([^"]*)"/)?.[1] ?? "") };
    }
  }
  if (link) texts.push(link);
  return { texts };
}

// What is compared: not spaces, control characters or ASCII punctuation. Not only letters:
// Unicode has whole alphabets that it counts as symbols (circled, squared, flags).
const COMPARED = /[\p{L}\p{N}]|[^\p{ASCII}\p{Cc}\s]/u;

/** A text's characters that are compared, in upper case (the page shows an alert's NOTE as Note), and where each one is in it. */
function letters(text) {
  let found = "";
  const places = [];
  let place = 0;
  for (const character of text) {
    if (COMPARED.test(character)) {
      const upper = character.toUpperCase();
      found += upper;
      for (let i = 0; i < upper.length; i++) places.push(place);
    }
    place += character.length;
  }
  return { found, places };
}

/**
 * Compares a source with its page. `unseen` is what the page does not show, as a line for
 * the log, or null. `placeholders` is where each placeholder that the page leaves out
 * starts, when nothing else is missing.
 */
export function compare(source, html, repository) {
  const missing = (reason, at) => ({ unseen: at === undefined ? reason : `${reason} ${JSON.stringify(source.slice(Math.max(0, at - 30), at + 60))}`, placeholders: [] });
  const { texts, unknown } = pageTexts(html);
  if (unknown) return missing(`the page has ${JSON.stringify(unknown)}`);
  // Written as an entity, its name or number is what the page does not show.
  if (hasInvisibleCharacter(source)) return missing("there is an invisible character");

  const comments = (text) => text.split("<!--").length;
  if (comments(source) > comments(texts.map(({ text }) => text).join(""))) return missing("the page does not show", source.indexOf("<!--"));

  const { found, places } = letters(source);
  // The parts to skip: where one starts → where it ends, counted in letters.
  const count = (place) => {
    let [low, high] = [0, places.length];
    while (low < high) {
      const middle = (low + high) >> 1;
      if (places[middle] < place) low = middle + 1;
      else high = middle;
    }
    return low;
  };
  const skips = new Map();
  for (const pattern of [...UNSHOWN, PLACEHOLDER]) {
    for (const { index, indices } of source.matchAll(pattern)) {
      const [start, end] = indices[1].map(count);
      if (!skips.has(start)) skips.set(start, { end, placeholder: pattern === PLACEHOLDER ? index : null });
    }
  }

  // The ways to match the page so far: how many letters of the source each one has gone
  // through → the placeholders it skipped, the last one first.
  let furthest = 0;
  const reach = (ways, start, skipped) => {
    let [at, list] = [start, skipped];
    while (!ways.has(at)) {
      ways.set(at, list);
      furthest = Math.max(furthest, at);
      const next = skips.get(at);
      if (!next) return;
      if (next.placeholder !== null) list = { placeholder: next.placeholder, before: list };
      at = next.end;
    }
  };
  const follow = (from, text) => {
    let ways = from;
    // By UTF-16 units, as `found[at]` reads them: an emoji has two.
    for (const letter of letters(text).found.split("")) {
      if (!ways.size || ways.size > MAX_WAYS) return new Map();
      const next = new Map();
      for (const [at, skipped] of ways) if (found[at] === letter) reach(next, at + 1, skipped);
      ways = next;
    }
    return ways;
  };
  let ways = new Map();
  reach(ways, 0, null);
  for (const shown of texts) {
    const sources = shown.address === undefined ? [shown.text] : linkSources(shown, repository);
    // The first source, a link's text alone, wins where two lead to the same place.
    ways = new Map(sources.flatMap((text) => [...follow(ways, text)]).reverse());
    if (ways.size > MAX_WAYS) ways = new Map();
    if (!ways.size) break;
  }
  if (!ways.has(found.length)) return missing("the page does not show", places[furthest] ?? source.length);

  const placeholders = [];
  for (let list = ways.get(found.length); list; list = list.before) placeholders.unshift(list.placeholder);
  return placeholders.length ? { ...missing("the page does not show", placeholders[0]), placeholders } : { unseen: null, placeholders };
}

/** The source with a backslash before each of those placeholders, so that the page shows them. */
export function showPlaceholders(source, placeholders) {
  const parts = placeholders.map((place, i) => source.slice(placeholders[i - 1] ?? 0, place));
  return [...parts, source.slice(placeholders.at(-1) ?? 0)].join("\\");
}
