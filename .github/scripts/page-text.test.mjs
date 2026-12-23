// Tests of the comparison between a plan and its page (D90): node --test ".github/scripts/*.test.mjs"
//
// page-text.fixtures.json has what GitHub's own renderer answered on December 23, 2026
// for each source, as `render` in draft-plan.mjs asks for it (`POST /markdown`, mode
// `gfm`, this repository as context), without the `data-run-id` of formulas. So these
// tests say how GitHub reads each form, not how we think it does.
import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { compare, showPlaceholders } from "./page-text.mjs";

const REPO = "SepiaTB/nokoe";
const { hidden, shown, placeholders } = JSON.parse(readFileSync(new URL("./page-text.fixtures.json", import.meta.url), "utf8"));
const page = (html) => `<p dir="auto">${html}</p>`;

test("the fixtures cover the forms that matter", () => {
  const names = (list) => list.map(({ name }) => name);
  for (const name of ["comment", "titledDefinition", "definition", "linkTitle", "linkAddress", "imageAlt", "attribute", "rp", "details", "entityZeroWidth", "falseFence", "tableCell", "issueQuery"]) assert.ok(names(hidden).includes(name), name);
  for (const name of ["comment", "nested", "quoteFence", "issue", "commit"]) assert.ok(names(shown).includes(name), name);
});

for (const { name, source, html } of hidden) {
  test(`compare: refuses what the page does not show as it is: ${name}`, () => {
    const { unseen, placeholders: found } = compare(source, html, REPO);
    assert.match(unseen ?? "", /^(?:the page (?:does not show|has) "|there is an invisible character$)/);
    assert.ok(!unseen.includes("\n"), "one line for the log");
    assert.deepEqual(found, [], "and it is not taken for a placeholder");
  });
}

for (const { name, source, html } of shown) {
  test(`compare: accepts what the page shows: ${name}`, () => {
    assert.deepEqual(compare(source, html, REPO), { unseen: null, placeholders: [] });
  });
}

test("compare: finds each placeholder the page leaves out, and a backslash makes the page show it", () => {
  const [before, after] = placeholders;
  const { unseen, placeholders: found } = compare(before.source, before.html, REPO);
  assert.match(unseen, /^the page does not show "Closes #<this issue>/);
  assert.deepEqual(found.map((place) => before.source.slice(place).match(/^<[^>]*>/)[0]), ["<this issue>", "<String>", "<id>"], "not the one in backticks");
  assert.equal(showPlaceholders(before.source, found), after.source);
  assert.deepEqual(compare(after.source, after.html, REPO), { unseen: null, placeholders: [] });
  assert.equal(showPlaceholders("nothing to show", []), "nothing to show");
});

test("compare: a placeholder with something else missing is not the only problem", () => {
  const { unseen, placeholders: found } = compare("Closes #<this issue>. <!-- run this first -->", page("Closes #. "), REPO);
  assert.match(unseen, /run this first/);
  assert.deepEqual(found, []);
});

test("compare: an invisible character is refused, though the page has it too", () => {
  for (const character of ["\u200B", "\u00AD", "\u202E", "\u{E0041}"]) {
    assert.equal(compare(`Shown${character} too.`, page(`Shown${character} too.`), REPO).unseen, "there is an invisible character");
  }
});

test("compare: a page that says less, more or something else, or that cannot be read", () => {
  assert.equal(compare("One two.", page("One two."), REPO).unseen, null);
  for (const html of ["", page("One"), page("One two three."), page("Two one."), page("One tw0."), "<p>One two.<!-- x --></p>", "One < two.", page('One two.<img alt="">')]) {
    assert.ok(compare("One two.", html, REPO).unseen, html);
  }
});

test("compare: only the languages it knows may go unshown", () => {
  const block = (language) => [`\`\`\`${language}\nlet a;\n\`\`\``, '<pre class="notranslate"><code class="notranslate">let a;\n</code></pre>', REPO];
  assert.equal(compare(...block("rust")).unseen, null);
  assert.equal(compare(...block("TSX")).unseen, null);
  for (const language of ["ignore", "rust ignore", "mermaid", "math"]) assert.ok(compare(...block(language)).unseen, language);
});

// The longest body, and a bound far over what each one takes (a tenth of a second here).
test("compare: time stays short on a source made to have many ways to match", () => {
  const LENGTH = 60_000;
  const escaped = (text) => text.replaceAll("&", "&amp;").replaceAll("<", "&lt;").replaceAll(">", "&gt;");
  for (const unit of ["1.\n", "<a>", "<a a>\n", "&lt;", "<br>", "- [x] \n", "`", "```sh\n", "[1](", " ", "> ", "1"]) {
    const source = unit.repeat(LENGTH / unit.length);
    for (const html of [page(escaped(source)), page("1".repeat(LENGTH / 2)), page(""), "<a>".repeat(LENGTH / 3), '<a href="1">1</a>'.repeat(3000)]) {
      const start = performance.now();
      compare(source, html, REPO);
      const ms = performance.now() - start;
      assert.ok(ms < 2000, `${Math.round(ms)} ms on ${JSON.stringify(unit)} with ${html.slice(0, 30)}`);
    }
  }
});
