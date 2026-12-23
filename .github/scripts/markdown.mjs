// What the issue workflows need to know about Markdown written by anyone (D89): text
// GitHub does not show, code fences, and plain text for a notice.

// Characters nobody sees on a page: those Unicode says are not displayed (zero-width
// ones, direction controls, blank fillers, the soft hyphen, the byte order mark, and the
// tag and variation blocks that can carry hidden text), and a few that it does not say it
// of: the blank Braille pattern, the annotation marks and the empty note head. Emoji use
// three of them, which count only where no emoji has them: the selectors for text or
// emoji style, one after an emoji (or in a keycap, `1` + selector + U+20E3), and the
// joiner, between two.
const INVISIBLE_CHARACTER = [
  "(?![\\u200D\\uFE0E\\uFE0F])\\p{Default_Ignorable_Code_Point}",
  "[\\u2800\\uFFF9-\\uFFFB\\u{1D159}]",
  "(?<!\\p{Extended_Pictographic}|[#*0-9](?=.\\u20E3))[\\uFE0E\\uFE0F]",
  "(?<![\\p{Extended_Pictographic}\\p{Emoji_Modifier}\\uFE0F])\\u200D",
  "\\u200D(?!\\p{Extended_Pictographic})",
].join("|");
const INVISIBLE = new RegExp(INVISIBLE_CHARACTER, "u");
const INVISIBLE_ALL = new RegExp(INVISIBLE_CHARACTER, "gu");

// A link reference definition (`[label]: destination "title"`) is never shown; with a
// title, as in `[//]: # (text)`, it can hold text.
const DEFINITION = /^ {0,3}\[[^\]\n]+\]:[ \t]*\S+(?:[ \t]+(?:"[^"\n]*"|'[^'\n]*'|\([^)\n]*\)))?[ \t]*$/;
const TITLED_DEFINITION = /^ {0,3}\[[^\]\n]+\]:[ \t]*\S+[ \t]+(?:"[^"\n]*"|'[^'\n]*'|\([^)\n]*\))[ \t]*$/;

// An image, `![alt](address "title")`; a bracket opened inside either part closes before
// the next one opens. So a match that fails stops at the next image, and any text takes
// linear time (an issue can have over 80,000 characters). The heading pattern in plainText
// stays on its line (`[ \t]`, not `\s`) for the same reason.
const IMAGE = /!\[(?:[^[\]]|\[[^[\]]*\])*\]\((?:[^()]|\([^()]*\))*\)/g;

/** Whether a text has a character nobody sees on a page. */
export function hasInvisibleCharacter(text) {
  return INVISIBLE.test(text);
}

/** For each line, whether it is a code fence or inside a fenced code block. */
export function fenced(lines) {
  let open = null;
  return lines.map((line) => {
    const fence = line.match(/^ {0,3}(`{3,}|~{3,})/);
    if (open) {
      if (fence && fence[1][0] === open[0] && fence[1].length >= open.length && !line.slice(line.indexOf(fence[1]) + fence[1].length).trim()) open = null;
      return true;
    }
    if (fence) {
      open = fence[1];
      return true;
    }
    return false;
  });
}

/**
 * Text the issue page does not show, of the kinds an ordinary issue does not have: an
 * HTML comment, a link definition with a title, or an invisible character. Not what
 * ordinary issues carry too: an image's alt text (GitHub writes one for every pasted
 * screenshot, often the file's name), a title shown on hover, an HTML attribute, or a
 * plain link definition. So `false` does not mean that the page shows everything.
 */
export function hasHiddenText(text = "") {
  if (text.includes("<!--") || hasInvisibleCharacter(text)) return true;
  return text.split(/\r?\n/).some((line) => TITLED_DEFINITION.test(line));
}

/** Markdown as one line of plain text: without hidden text, code blocks, images or HTML tags. */
export function plainText(text = "") {
  const lines = text.replace(/<!--[\s\S]*?(?:-->|$)/g, " ").split(/\r?\n/);
  const code = fenced(lines);
  return lines
    .filter((line, i) => !code[i] && !DEFINITION.test(line))
    .join("\n")
    .replace(INVISIBLE_ALL, "")
    .replace(IMAGE, " ")
    .replace(/<\/?[A-Za-z][A-Za-z0-9-]*(?:\s[^<>]*)?\/?>/g, " ")
    .replace(/^[ \t]*#{1,6}(?:[ \t]+|$)/gm, "")
    .replace(/_No response_/g, " ")
    .replace(/\s+/g, " ")
    .trim();
}
