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
