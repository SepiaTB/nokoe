// What the issue workflows need to know about Markdown written by anyone (D89): text
// GitHub does not show, code fences, and plain text for a notice.

// Characters GitHub does not show: zero-width ones (not the joiner, which emoji use),
// direction controls, fillers that render as blanks, the soft hyphen, the byte order
// mark, and the tag and variation blocks that can carry hidden text.
const INVISIBLE_CLASS = "\\u00AD\\u034F\\u115F\\u1160\\u17B4\\u17B5\\u180E\\u200B\\u200C\\u200E\\u200F\\u202A-\\u202E\\u2060-\\u2064\\u2066-\\u2069\\u3164\\uFEFF\\uFFA0\\u{E0000}-\\u{E007F}\\u{E0100}-\\u{E01EF}";
const INVISIBLE = new RegExp(`[${INVISIBLE_CLASS}]`, "u");
const INVISIBLE_ALL = new RegExp(`[${INVISIBLE_CLASS}]`, "gu");

// A link reference definition (`[label]: destination "title"`) is never shown; with a
// title, as in `[//]: # (text)`, it can hold text.
const DEFINITION = /^ {0,3}\[[^\]\n]+\]:[ \t]*\S+(?:[ \t]+(?:"[^"\n]*"|'[^'\n]*'|\([^)\n]*\)))?[ \t]*$/;
const TITLED_DEFINITION = /^ {0,3}\[[^\]\n]+\]:[ \t]*\S+[ \t]+(?:"[^"\n]*"|'[^'\n]*'|\([^)\n]*\))[ \t]*$/;

// An image, `![alt](address "title")`; a bracket opened inside either part closes before
// the next one opens. So a match that fails stops at the next image, and any text takes
// linear time (an issue has up to 65,536 characters). The heading pattern in plainText
// stays on its line (`[ \t]`, not `\s`) for the same reason.
const IMAGE = /!\[(?:[^[\]]|\[[^[\]]*\])*\]\((?:[^()]|\([^()]*\))*\)/g;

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
  if (text.includes("<!--") || INVISIBLE.test(text)) return true;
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
