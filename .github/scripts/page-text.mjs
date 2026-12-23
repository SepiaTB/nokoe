// Whether an issue's page shows everything its Markdown source says (D90). The maintainer
// reviews a drafted plan on its page; the agent that implements it reads the source, in a
// session with a shell. So every letter and digit of the source, and every character that
// is not ASCII, has to be on the page, in the same order, except the few things named
// here. Anything else is not shown, however it is written: a comment, a link's title or
// address, a definition, an image, a tag, a table's extra cell... The page is GitHub's own
// HTML (`POST /markdown`), which also says what is a code block: `fenced` in markdown.mjs
// does not always agree with it.
//
// What may go unseen (a list's number, a code block's language...) may do so only where
// the page has what it makes (an item of a numbered list, a code block...): anywhere else
// it is as hidden as a word, and enough of them spell one.
//
// ASCII punctuation is Markdown's syntax, so it is not compared, except what opens or
// closes something hidden (`<!`, `<?`, `-->`, `?>`, `]:`). What is left is in D90's risks.
import { hasInvisibleCharacter } from "./markdown.mjs";

// The elements whose text the page displays as it is. Not here, so refused: a collapsed
// section, an image, a formula or a diagram (drawn from their source), `<rp>`...
const DISPLAYED = new Set(
  "a blockquote br code del div em g-emoji h1 h2 h3 h4 h5 h6 hr input li markdown-accessiblity-table ol p path pre span strong svg table tbody td th thead tr tt ul".split(" "),
);

// What the page has too but nobody sees there as it is: a control character, but the tab and
// the line break; a letter, a digit or a mark out of Latin-1, since it can pass for a Latin
// one (Cyrillic, full-width, a dotless i...; emoji need three of the marks); and anything but
// ASCII in an address's host (up to 253 characters), where a symbol can pass for a slash. A
// host cannot have an ellipsis, so one there only stands for what is left out.
const MISLEADING = /(?!\r\n)[^\P{Cc}\t\n]|(?=[\p{L}\p{M}\p{N}])[^\0-\xFF\uFE0E\uFE0F\u20E3]|[^\p{ASCII}\s\u2026](?<=:\/\/[^\s/?#"`<>)]{0,300})/u;

/** Why a text would not be read on the page as it is, as a line for the log, or null. */
export function misleading(text) {
  if (hasInvisibleCharacter(text)) return "there is an invisible character";
  const { 0: character, index } = MISLEADING.exec(text) ?? [];
  if (!character) return null;
  const code = character.codePointAt(0).toString(16).toUpperCase().padStart(4, "0");
  return `there is a control character or one that can pass for another, U+${code}, after ${JSON.stringify(text.slice(Math.max(0, index - 40), index))}`;
}

// The languages a code block may name: the page does not show the name.
const LANGUAGES = new Set(
  "bash c cmd console cpp css diff html ini java javascript js json jsonc jsx kotlin markdown md mjs objc patch plist powershell ps1 python rs ruby rust sh shell sql svg swift text toml ts tsx txt typescript xml yaml yml zsh".split(" "),
);

// The most columns of space before a text in a line of code. A block of code does not wrap
// its lines, so what comes after more is out of sight, with nothing to say that it is
// there. The backlog's plans have at most 25.
const MAX_GAP = 40;
const TAB = 8;

// What the source has and the page shows as something else (`text` is the part that does
// not show). Each one is taken only where the page has that something: see `compare`.
const LINE_START = "^[ \\t>*+\\-\\d.)]*";
const TOKENS = {
  number: numbers,
  language: pattern(`${LINE_START}(?:\`{3,}|~{3,})[ \\t]*(${[...LANGUAGES].join("|")})[ \\t\\r]*$`, "dgim"),
  tick: pattern(`${LINE_START}\\[(x)\\](?=\\s)`, "dgim"),
  entity: pattern("&(amp|lt|gt|quot|apos|nbsp|#39);", "dg"),
  break: pattern("<(br)[ \\t]*/?>", "dgi"),
};

/** Finds the first group of an expression all over a source. */
function pattern(expression, flags) {
  const regex = new RegExp(expression, flags);
  return (source) => [...source.matchAll(regex)].map(({ 1: text, indices }) => ({ text, start: indices[1][0], end: indices[1][1] }));
}

/** The numbers that may start a list's item: at the start of a line, also after others (`1. 2. a`). */
function numbers(source) {
  const lines = source.matchAll(/^(?:[ \t>*+-]|\d{1,9}[.)])+/gm);
  return [...lines].flatMap(({ 0: start, index }) => [...start.matchAll(/\d+/g)].map(({ 0: text, index: at }) => ({ text, start: index + at, end: index + at + text.length })));
}

// A placeholder or a type written as text, like `<this issue>` or `Option<String>`: GitHub
// takes it for a tag it does not know and leaves it out. Without quotes or `=`, so never
// a tag with attributes.
const PLACEHOLDER = pattern("<((?!br[ \\t]*>)[A-Za-z][\\p{L}\\p{N} _.,'#\\u2026-]*)>", "dgiu");

// What opens or closes something that the page does not show: a comment, an instruction
// or a declaration, and a link's definition. Each is compared like a letter, so one in the
// source has to be on the page at the same place. In the source they are looked for in
// more forms than on the page: a visible one always counts for its own source, so it
// cannot stand for a hidden one. (Lower-case letters: the compared ones are upper case.)
const LESS = { page: "(?:<|&(?:amp;)*lt;)", source: "(?:<|&(?:amp\\\\*;)*lt\\\\*;)" };
const MORE = { page: "(?:>|&(?:amp;)*gt;)", source: "(?:>|&(?:amp\\\\*;)*gt\\\\*;)" };
const MARKS = {
  page: new RegExp(`(?<a>${LESS.page}[!?])|(?<b>--${MORE.page}|\\?${MORE.page})|(?<c>\\]:)`, "g"),
  source: new RegExp(`(?<a>${LESS.source}\\\\*[!?])|(?<b>-\\\\*-\\\\*${MORE.source}|\\?\\\\*${MORE.source})|(?<c>\\]\\\\*:)`, "g"),
};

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

/** Whether a link's text says its address: the same, or a page of the repository whose words the text has, together and in order. */
function tells(text, address, repository) {
  if (address === text || shortened(text, address, repository).includes(address)) return true;
  const home = `https://github.com/${repository}/`;
  // As a browser reads it: with `..`, a page that starts like one of the repository is another.
  if (!address.startsWith(home) || !URL.canParse(address) || new URL(address).href !== address) return false;
  const [said, path] = [text, address.slice(home.length)].map((part) => words(part).filter((word) => !KINDS.has(word)));
  return !path.length || ` ${said.join(" ")} `.includes(` ${path.join(" ")} `);
}

/** What the source may have where the page has a link: its text, what GitHub shortens to it, and an address it tells. */
function linkSources({ text, address }, repository) {
  const own = text.replaceAll("\0", "").trim();
  const sources = [text, ...shortened(own, address, repository)];
  if (tells(own, address, repository)) sources.push(`${text} ${address}`, address);
  return sources;
}

const NAMED = { amp: "&", lt: "<", gt: ">", quot: '"', apos: "'", nbsp: "\u00A0" };
const decoded = (text) =>
  text.replace(/&(?:(amp|lt|gt|quot|apos|nbsp)|#(\d{1,7})|#x([0-9a-f]{1,6}));/gi, (all, name, decimal, hex) => {
    if (name) return NAMED[name.toLowerCase()];
    const code = decimal ? Number(decimal) : parseInt(hex, 16);
    return code <= 0x10ffff ? String.fromCodePoint(code) : all;
  });

/**
 * What GitHub's HTML displays, in order: texts, links with their address, and the items,
 * code blocks, boxes and breaks where a part of the source may go unseen. Or `unknown`,
 * the first thing in it that may not be displayed.
 */
function pageParts(html) {
  const token = /([^<]+)|<(\/?)([A-Za-z][A-Za-z0-9-]*)((?:[^<>"']|"[^"]*"|'[^']*')*)>/y;
  const parts = [];
  // For each list that is open, the number of its first item and of the next; null, bullets.
  const lists = [];
  let link = null;
  let code = null;
  const addText = (text) => {
    if (code !== null) code += text;
    if (link) link.text += text;
    else if (parts.at(-1)?.text !== undefined && parts.at(-1).address === undefined) parts.at(-1).text += text;
    else parts.push({ text });
  };
  while (token.lastIndex < html.length) {
    const at = token.lastIndex;
    const match = token.exec(html);
    if (!match) return { unknown: html.slice(at, at + 20) };
    const [all, text, closing, written, attributes] = match;
    if (text !== undefined) {
      addText(decoded(text));
      continue;
    }
    const name = written.toLowerCase();
    const attribute = (key) => attributes.match(new RegExp(`\\s${key}="([^"]*)"`))?.[1];
    if (!DISPLAYED.has(name)) return { unknown: `<${name}>` };
    // Only the source gives a link a title. `lang` is the first word after a block's fence
    // that is not a language GitHub colours, and it may be only punctuation.
    if (name === "a" && attribute("title") !== undefined) return { unknown: all };
    if (name === "pre" && !LANGUAGES.has((attribute("lang") ?? "text").toLowerCase())) return { unknown: all };
    // Colours in a block of code split its words with <span>. Any other tag ends a text:
    // "<" and "!" on its two sides are not the start of a comment.
    if (name !== "span") addText("\0");
    if (name === "a") {
      if (link) parts.push(link);
      link = closing ? null : { text: "", address: decoded(attribute("href") ?? "") };
      // The letters of an address are compared like any other, so one without any is refused.
      if (link && !/[a-z]/i.test(link.address.replace(/%[0-9a-f]{2}/gi, ""))) return { unknown: all };
    } else if (name === "pre") {
      const hidden = closing && outOfSight(code ?? "");
      if (hidden) return { unknown: hidden };
      code = closing ? null : "";
      if (!closing) parts.push({ may: "language" });
    } else if (name === "ol" || name === "ul") {
      if (closing) lists.pop();
      else lists.push(name === "ol" ? { first: Number(attribute("start") ?? 1), next: Number(attribute("start") ?? 1) } : null);
    } else if (name === "li" && !closing && lists.at(-1)) {
      const list = lists.at(-1);
      // Its own number; or the first item's, as in a list with "1." in every item.
      parts.push({ must: "number", be: [String(list.next), String(list.first)] });
      list.next += 1;
    } else if (name === "input" && /\schecked\b/.test(attributes)) {
      parts.push({ must: "tick" });
    } else if (name === "br") {
      // Also at the end of each line of a paragraph, where the source has no <br>.
      parts.push({ may: "break" });
    }
  }
  if (link) parts.push(link);
  return { parts };
}

/** The first text in a block of code that comes after more than MAX_GAP columns of space, for the log, or undefined. */
function outOfSight(code) {
  for (const { 0: gap, index } of code.matchAll(/[^\S\r\n]+/g)) {
    const columns = gap.length + (TAB - 1) * (gap.split("\t").length - 1);
    if (columns <= MAX_GAP) continue;
    const after = code.slice(index + gap.length).match(/^[^\r\n]{1,60}/)?.[0];
    if (after) return `${columns} columns of space in a line of code, and then: ${after}`;
  }
  return undefined;
}

// What is compared: not spaces or ASCII punctuation. Not only letters: Unicode has whole
// alphabets that it counts as symbols (circled, squared, flags).
const COMPARED = /[A-Za-z0-9]|[^\p{ASCII}\s]/u;
// On the page, also what an entity may show: `&lt;` is one "<" there.
const ENTITY = { "&": "amp", "<": "lt", ">": "gt", '"': "quot", "'": ["apos", "#39"], "\u00A0": "nbsp" };

/**
 * A text's characters that are compared, in upper case (the page shows an alert's NOTE as
 * Note), with its marks and, for the page, what an entity may show; and where each is in it.
 */
function letters(text, side) {
  let found = "";
  const places = [];
  const add = (letter, place) => {
    found += letter;
    for (let i = 0; i < letter.length; i++) places.push(place);
  };
  const marks = new Map([...text.matchAll(MARKS[side])].map(({ index, groups }) => [index, Object.keys(groups).find((name) => groups[name])]));
  let place = 0;
  for (const character of text) {
    if (marks.has(place)) add(marks.get(place), place);
    if (COMPARED.test(character)) add(character.toUpperCase(), place);
    else if (side === "page" && Object.hasOwn(ENTITY, character)) add(character, place);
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
  // Written as an entity, its name or number is what the page does not show.
  const reason = misleading(source);
  if (reason) return missing(reason);
  const { parts, unknown } = pageParts(html);
  if (unknown) return missing(`the page has ${JSON.stringify(unknown)}`);

  const { found, places } = letters(source, "source");
  // The parts that may go unseen: where one starts → where it ends, counted in letters.
  const count = (place) => {
    let [low, high] = [0, places.length];
    while (low < high) {
      const middle = (low + high) >> 1;
      if (places[middle] < place) low = middle + 1;
      else high = middle;
    }
    return low;
  };
  const from = (find) => new Map(find(source).map(({ text, start, end }) => [count(start), { text, place: start, end: count(end) }]));
  const tokens = Object.fromEntries(Object.entries(TOKENS).map(([kind, find]) => [kind, from(find)]));
  const skips = from(PLACEHOLDER);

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
      list = { placeholder: next.place - 1, before: list };
      at = next.end;
    }
  };
  /** The ways past a token of that kind, of those that are at one. */
  const take = (into, ways, kind, texts) => {
    for (const [at, skipped] of ways) {
      const token = tokens[kind].get(at);
      if (token && (!texts || texts.includes(token.text))) reach(into, token.end, skipped);
    }
    return into;
  };
  const follow = (start, text) => {
    let ways = start;
    // By UTF-16 units, as `found[at]` reads them: an emoji has two.
    for (const letter of letters(text, "page").found.split("")) {
      if (!ways.size || ways.size > MAX_WAYS) return new Map();
      if (Object.hasOwn(ENTITY, letter)) {
        ways = take(new Map(ways), ways, "entity", ENTITY[letter]);
        continue;
      }
      const next = new Map();
      for (const [at, skipped] of ways) if (found[at] === letter) reach(next, at + 1, skipped);
      ways = next;
    }
    return ways;
  };
  let ways = new Map();
  reach(ways, 0, null);
  for (const { text, address, may, must, be } of parts) {
    if (must) ways = take(new Map(), ways, must, be);
    else if (may) ways = take(new Map(ways), ways, may);
    else if (address === undefined) ways = follow(ways, text);
    // The first source, a link's text alone, wins where two lead to the same place.
    else ways = new Map(linkSources({ text, address }, repository).flatMap((form) => [...follow(ways, form)]).reverse());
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
