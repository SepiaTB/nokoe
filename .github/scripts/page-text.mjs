// Whether an issue's page shows everything its Markdown source says (D90). The maintainer
// reviews a drafted plan on its page; the agent that implements it reads the source, in a
// session with a shell. So every letter and digit of the source, and every character that
// is not ASCII, has to be on the page, in the same order, except the few things named
// here. Anything else is not shown, however it is written: a comment, a link's title, a
// definition, an image, a tag, a table's extra cell... The page is GitHub's own HTML
// (`POST /markdown`), which also says what is code and what is a link: `fenced` in
// markdown.mjs does not always agree with it.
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

// What the page has too but nobody sees there as it is.
const HOST = "[^\\s/?#\"`>)]{0,300}";
const MISLEADING = new RegExp([
  // Drawn as a space or as nothing: a control character (but the tab and the line break), a
  // separator of lines, U+FFFC.
  "(?![\\t\\n]|\\r\\n)[\\p{Cc}\\p{Zl}\\p{Zp}\\uFFFC]",
  // Can pass for a Latin letter or for punctuation: a letter or a digit out of Latin-1
  // (Cyrillic, full-width, a dotless i...), and any sign that is not common to every script
  // (a Hebrew hyphen, a dot over an i, an unassigned character). Emoji need four of them.
  "(?=[\\p{L}\\p{N}]|\\P{Script_Extensions=Common})[^\\0-\\xFF\\s\\u200D\\uFE0E\\uFE0F\\u20E3]",
  // Can pass for the slash that ends an address's host: any symbol there but a dash, an
  // ellipsis or an arrow, which join it to a text. A host is what follows `://` (curl also
  // takes one slash, or three), where an accent is refused too, or a name with a dot.
  `[^\\p{ASCII}\\s\\u2013\\u2014\\u2026\\u2190-\\u21FF](?<=:[\\\\/]+${HOST}|\\w\\.[A-Za-z]${HOST}\\P{L})`,
].join("|"), "u");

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

// What honest plans have and the page leaves out, though it can be written so that it shows:
// a link's address, in code after its text (only of a plain link: no bracket inside, and no
// escape or odd parenthesis in its address); and a placeholder or a type as text, like
// `<this issue>` or `Option<String>`, which GitHub takes for a tag it does not know, with a
// backslash (without quotes or `=`, so never a tag with attributes). One expression for
// both, so that no change is inside another.
const LEFT_OUT = /\[((?:[^[\]`]|`[^`]+`)+)\]\(((?:[^[\]()<>`\\]|\([^[\]()<>`\\]*\))+)\)|<(?![Bb][Rr] *>)[A-Za-z][\w .-]*>/g;

/** Each of them: what the page leaves out, from `start` to `end`, and what to write (`now`) instead of the whole (`was`, at `place`). */
function leftOut(source) {
  return [...source.matchAll(LEFT_OUT)].map(({ 0: was, 1: text, 2: address, index: place }) => {
    const end = place + was.length;
    return address ? { place, was, now: `${text} (\`${address}\`)`, start: end - address.length - 1, end } : { place, was, now: `\\${was}`, start: place, end };
  });
}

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

// The addresses GitHub shortens: an issue's (or a comment's), a commit's and a comparison's.
const SHORTENED = /^https:\/\/github\.com\/([\w.-]+\/[\w.-]+)\/(?:(?:issues|pull)\/(\d+)(?:#(?:issuecomment-|discussion_r|pullrequestreview-)\d+)?|commit\/([0-9a-f]{40})|compare\/(\S+))$/;

// A source with more ways than this to match its page was made to have them: the
// backlog's plans have at most four. The limit keeps the time short.
const MAX_WAYS = 50;

/** What the source may have where the page has a link: its text, or the address that is its text or that GitHub shortened to it, once or as `[address](address)`. */
function linkSources({ text, address }) {
  const own = text.replaceAll("\0", "").trim();
  const [, name, issue, commit, branches] = address.match(SHORTENED) ?? [];
  if (own !== address && !(name && own.includes(issue ? `#${issue}` : (commit?.slice(0, 7) ?? branches)))) return [text];
  const addresses = issue ? ["issues", "pull"].map((kind) => address.replace(/\/(?:issues|pull)\/(?=\d)/, `/${kind}/`)) : [address];
  return [text, ...addresses, ...addresses.map((one) => `${one} ${one}`), ...(issue ? [`${name}#${issue}`] : []), ...(commit ? [commit, `${name}@${commit}`] : [])];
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
 * the log, or null. `changes`, if nothing else is missing, are the ones that show it.
 */
export function compare(source, html) {
  const missing = (reason, at) => ({ unseen: at === undefined ? reason : `${reason} ${JSON.stringify(source.slice(Math.max(0, at - 30), at + 60))}`, changes: [] });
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
  const from = (find) => new Map(find(source).map((part) => [count(part.start), { ...part, end: count(part.end) }]));
  const tokens = Object.fromEntries(Object.entries(TOKENS).map(([kind, find]) => [kind, from(find)]));
  const skips = from(leftOut);

  // The ways to match the page so far: how many letters of the source each one has gone
  // through → the changes it needs, the last one first.
  let furthest = 0;
  const reach = (ways, start, changes) => {
    let [at, list] = [start, changes];
    while (!ways.has(at)) {
      ways.set(at, list);
      furthest = Math.max(furthest, at);
      const next = skips.get(at);
      if (!next) return;
      list = { ...next, before: list };
      at = next.end;
    }
  };
  /** The ways past a token of that kind, of those that are at one. */
  const take = (into, ways, kind, texts) => {
    for (const [at, changes] of ways) {
      const token = tokens[kind].get(at);
      if (token && (!texts || texts.includes(token.text))) reach(into, token.end, changes);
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
      for (const [at, changes] of ways) if (found[at] === letter) reach(next, at + 1, changes);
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
    else ways = new Map(linkSources({ text, address }).flatMap((form) => [...follow(ways, form)]));
    if (ways.size > MAX_WAYS) ways = new Map();
    if (!ways.size) break;
  }
  if (!ways.has(found.length)) return missing("the page does not show", places[furthest] ?? source.length);

  const changes = [];
  for (let list = ways.get(found.length); list; list = list.before) changes.unshift(list);
  return changes.length ? { ...missing("the page does not show", changes[0].place), changes } : { unseen: null, changes };
}

/** The source with those changes made. */
export function changed(source, changes) {
  return changes.reduceRight((text, { place, was, now }) => text.slice(0, place) + now + text.slice(place + was.length), source);
}
