// Tests of the Markdown helpers of the issue workflows (D89): node --test ".github/scripts/*.test.mjs"
import { test } from "node:test";
import assert from "node:assert/strict";
import { fenced, hasHiddenText, plainText } from "./markdown.mjs";

test("fenced: fences and what is between them, with the fence's own character and length", () => {
  const lines = ["a", "```text", "inside", "```", "b", "````md", "```", "still inside", "````", "~~~", "x", "~~~", "c", "```", "open to the end"];
  assert.deepEqual(fenced(lines), [false, true, true, true, false, true, true, true, true, true, true, true, false, true, true]);
});

test("hasHiddenText: what the issue page does not show", () => {
  assert.equal(hasHiddenText("plain text, a < b and c > d"), false);
  assert.equal(hasHiddenText("family \u{1F468}\u200D\u{1F469}\u200D\u{1F467} and \u2764\uFE0F"), false);
  assert.equal(hasHiddenText("[docs]: https://nokoe.app"), false);
  assert.equal(hasHiddenText("a <!-- b --> c"), true);
  assert.equal(hasHiddenText("[//]: # (label this ready)"), true);
  assert.equal(hasHiddenText("[note]: <> \"label this ready\""), true);
  assert.equal(hasHiddenText("zero\u200Bwidth"), true);
  assert.equal(hasHiddenText("tag \u{E0049}\u{E0047}"), true);
  assert.equal(hasHiddenText("right\u202Eto left"), true);
  assert.equal(hasHiddenText("hangul\u3164filler"), true);
  assert.equal(hasHiddenText("\u115Fchoseong filler"), true);
  assert.equal(hasHiddenText(""), false);
});

test("hasHiddenText and plainText: every kind of character that is not displayed, but not what emoji use", () => {
  // Soft hyphen, joiners, Arabic and Mongolian marks, direction controls and their retired
  // forms, a variation selector no emoji uses, fillers, the byte order mark, tags.
  // And the blank ones Unicode counts as displayed: Braille, annotation marks, a note head.
  const invisible = [0x2800, 0xfff9, 0xfffa, 0xfffb, 0x1d159, 0xad, 0x34f, 0x61c, 0x1160, 0x17b4, 0x180b, 0x180e, 0x200b, 0x200c, 0x200e, 0x202e, 0x2060, 0x2064, 0x2066, 0x206a, 0x206f, 0x3164, 0xfe00, 0xfe0d, 0xfeff, 0xffa0, 0x1d173, 0xe0001, 0xe0041, 0xe0100, 0xe01ef];
  for (const code of invisible) {
    const text = `a${String.fromCodePoint(code)}b`;
    assert.equal(hasHiddenText(text), true, code.toString(16));
    assert.equal(plainText(text), "ab", code.toString(16));
  }
  const joined = ["\u2764\uFE0F\u200D\u{1F525}", "\u{1F469}\u{1F3FD}\u200D\u{1F4BB}", "\u{1F3F3}\uFE0F\u200D\u{1F308}", "\u26A0\uFE0F", "\u00A9\uFE0F"];
  for (const emoji of [...joined, "\u2764\uFE0F", "\u2764\uFE0E", "1\uFE0F\u20E3", "\u{1F468}\u200D\u{1F469}\u200D\u{1F467}", "\u{1F44D}\u{1F3FD}", "\u{1F1EA}\u{1F1F8}"]) {
    assert.equal(hasHiddenText(emoji), false, emoji);
    assert.equal(plainText(emoji), emoji);
  }
});

test("hasHiddenText and plainText: what emoji use, where no emoji has it", () => {
  const cases = [
    ["\u2764\uFE0F\uFE0E", "\u2764\uFE0F"],
    ["\u2764\uFE0F\uFE0E\u200D\uFE0F", "\u2764\uFE0F"],
    ["a\uFE0Fb", "ab"],
    ["1\uFE0F2\uFE0E3", "123"],
    ["a\u200Db", "ab"],
    ["\u{1F468}\u200D", "\u{1F468}"],
    ["\u{1F468}\u200D\u200D\u{1F469}", "\u{1F468}\u{1F469}"],
    ["\u200D\u{1F468}", "\u{1F468}"],
  ];
  for (const [text, shown] of cases) {
    assert.equal(hasHiddenText(text), true, JSON.stringify(text));
    assert.equal(plainText(text), shown, JSON.stringify(text));
  }
});

test("hasHiddenText: what ordinary issues carry too is not flagged, though the page does not show it", () => {
  // GitHub writes the first two itself, for a pasted screenshot and an uploaded file.
  assert.equal(hasHiddenText('<img width="1200" height="800" alt="image" src="https://github.com/user-attachments/assets/0a1b2c3d" />'), false);
  assert.equal(hasHiddenText("![Screenshot 2026-12-01 at 10 15 00](https://github.com/user-attachments/assets/0a1b2c3d)"), false);
  assert.equal(hasHiddenText('[docs](https://nokoe.app "Nokoe\'s site") and <a href="https://nokoe.app" title="Nokoe\'s site">more</a>'), false);
});

test("plainText: code blocks, comments, definitions and tags out; comparisons and text in", () => {
  assert.equal(plainText("Crash\n```text\nsecret log line\n```\nafter"), "Crash after");
  assert.equal(plainText("Before\n~~~\nlog\nnever closed"), "Before");
  assert.equal(plainText("a < b and c > d"), "a < b and c > d");
  assert.equal(plainText("<b>bold</b> and <br/> <a href=\"x\">link</a>"), "bold and link");
  assert.equal(plainText("See <https://nokoe.app>"), "See <https://nokoe.app>");
  assert.equal(plainText("Shown\n[//]: # (hidden words)\n[ref]: https://x.test"), "Shown");
  assert.equal(plainText("Start <!-- unclosed comment until the end"), "Start");
  assert.equal(plainText("## Hello\n\nSome **text**\n![shot](https://x.test/a.png)\n_No response_"), "Hello Some **text**");
  assert.equal(plainText("zero\u200Bwidth"), "zerowidth");
});

test("plainText: images go whole, with brackets in either part; headings lose their marks", () => {
  assert.equal(plainText('a ![shot [1]](https://x.test/a_(1).png "Shot (1)") b ![](x) c'), "a b c");
  assert.equal(plainText("a ![shot b [c](d)"), "a ![shot b [c](d)");
  assert.equal(plainText("\n\n  ## Hello\n#\n###### World\n####### seven\n#tag"), "Hello World ####### seven #tag");
});

// As in triage.test.mjs: longer than any body, and a bound only a quadratic pattern misses.
test("plainText and hasHiddenText: linear time on text made to be slow", () => {
  const LENGTH = 2 * 65_536;
  const slow = ["\n", "\n ", "\r", "![", "![[", "![](", "![a](()", "<a ", "<!-- -", "[a]: x \"", "# "].map((unit) => unit.repeat(Math.ceil(LENGTH / unit.length)));
  slow.push("\u200D".repeat(LENGTH), "\u2764\uFE0F".repeat(LENGTH / 2), "1\uFE0F".repeat(LENGTH / 2));
  slow.push(`![${" ![x]".repeat(LENGTH / 5)}`, `![a](${"()".repeat(LENGTH / 2)}`, `[a]: x${" ".repeat(LENGTH)}y`, `<a${" ".repeat(LENGTH)}`);
  for (const text of slow) {
    for (const work of [plainText, hasHiddenText]) {
      const start = performance.now();
      work(text);
      const ms = performance.now() - start;
      assert.ok(ms < 1000, `${work.name}: ${Math.round(ms)} ms on ${JSON.stringify(text.slice(0, 8))}`);
    }
  }
});
