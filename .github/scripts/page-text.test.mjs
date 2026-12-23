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
  for (const name of ["numbersInstruction", "numbersOfList", "languagesHidden", "codeDefinition", "paidInPlace", "spacesInCode", "linkUp", "comment", "titledDefinition", "definition", "linkTitle", "linkAddress", "imageAlt", "attribute", "rp", "details", "entityZeroWidth", "falseFence", "tableCell", "issueQuery"]) assert.ok(names(hidden).includes(name), name);
  for (const name of ["warningSign", "numbers", "marksInCode", "comment", "nested", "quoteFence", "issue", "commit"]) assert.ok(names(shown).includes(name), name);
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

test("compare: a list's number may be its own or the first one, never another", () => {
  const list = (html, ...numbers) => compare(numbers.map((number, i) => `${number}. ${"abc"[i]}`).join("\n"), `${html}\n<li>a</li>\n<li>b</li>\n<li>c</li>\n</ol>`, REPO).unseen;
  assert.equal(list("<ol>", 1, 2, 3), null);
  assert.equal(list("<ol>", 1, 1, 1), null);
  assert.equal(list('<ol start="7">', 7, 8, 9), null);
  assert.equal(list('<ol start="7">', 7, 7, 7), null);
  for (const numbers of [[1, 2, 4], [1, 3, 3], [1, 2, "03"], ["01", 2, 3], [7, 8, 9]]) assert.ok(list("<ol>", ...numbers), numbers.join());
  assert.ok(compare("1. a\n2. b", "<ul>\n<li>a</li>\n<li>b</li>\n</ul>", REPO).unseen, "bullets have no number");
  assert.ok(compare("a\n2. b", page("a b"), REPO).unseen, "nor has a paragraph");
});

test("compare: what may go unseen needs its element on the page, once for each", () => {
  const code = "<pre><code>a\n</code></pre>";
  const box = '<input type="checkbox" disabled="" checked="">';
  const cases = [
    ["```sh\na\n```", code, page("a")],
    ["```sh\n```\n```sh\na\n```", `<pre></pre>${code}`, code],
    ["```\na\n```\n```sh\n```", `${code}<pre></pre>`, code],
    ["- [x] a", `<ul><li>${box} a</li></ul>`, '<ul><li><input type="checkbox" disabled=""> a</li></ul>'],
    ["a<br>b", page("a<br>b"), page("a b")],
    ["a<br><br>b", page("a<br><br>b"), page("a<br>b")],
    ["a &lt; b", page("a &lt; b"), page("a &gt; b")],
    ["a &lt;&lt; b", page("a &lt;&lt; b"), page("a &lt; b")],
  ];
  for (const [source, shows, lacks] of cases) {
    assert.equal(compare(source, shows, REPO).unseen, null, source);
    assert.ok(compare(source, lacks, REPO).unseen, source);
  }
  // Without a box on the page, a ticked one is not there; with one, the source has to tick it.
  assert.ok(compare("- [ ] a", `<ul><li>${box} a</li></ul>`, REPO).unseen);
});

test("compare: a line of code has no text after more than 40 columns of space", () => {
  const code = (text) => compare(`\`\`\`\n${text}\n\`\`\``, `<pre><code>${text}\n</code></pre>`, REPO).unseen;
  for (const gap of [" ".repeat(40), "\t".repeat(5), `${" ".repeat(41)}\n`, "\n".repeat(60), `${" ".repeat(30)}\n${" ".repeat(30)}`]) assert.equal(code(`a${gap}b`), null, JSON.stringify(gap));
  for (const gap of [" ".repeat(41), `${"\t".repeat(5)} `, "\u00A0".repeat(41), `${" ".repeat(20)}\u3000${" ".repeat(20)}`, `\n${" ".repeat(41)}`]) assert.match(code(`a${gap}b`), /columns of space in a line of code, and then: b"$/, JSON.stringify(gap));
  assert.ok(code(`${" ".repeat(41)}b`), "at the start too");
  // The colours of the code do not split a gap.
  const colours = `<pre>a<span> ${" ".repeat(20)}</span>${" ".repeat(20)}<span>b</span></pre>`;
  assert.ok(compare(`\`\`\`\na${" ".repeat(41)}b\n\`\`\``, colours, REPO).unseen);
  // Out of a block of code, spaces are one, and a line wraps.
  assert.equal(compare(`a${" ".repeat(60)}b`, page(`a${" ".repeat(60)}b`), REPO).unseen, null);
});

test("compare: what looks like the start or the end of a comment, written with a backslash, is on the page", () => {
  assert.equal(compare("Write <\\!-- a --\\>, [b]\\: c.", page("Write &lt;!-- a --&gt;, [b]: c."), REPO).unseen, null);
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
  for (const unit of ["1. ", "\t1) a\n", "<!-", "-->", "?>", "]:", "]\\", "&amp;", "```sh\n<br>\n- [x] a\n", "1.\n", "<a>", "<a a>\n", "&lt;", "<br>", "- [x] \n", "`", "```sh\n", "[1](", " ", "> ", "1"]) {
    const source = unit.repeat(LENGTH / unit.length);
    const items = `<ol>${"<li></li>".repeat(5000)}</ol>`;
    for (const html of [items, page("&lt;".repeat(LENGTH / 2)), page("<br>".repeat(10_000)), `<pre>${escaped(source)}</pre>`, "<pre></pre>".repeat(5000), page(escaped(source)), page("1".repeat(LENGTH / 2)), page(""), "<a>".repeat(LENGTH / 3), '<a href="1">1</a>'.repeat(3000)]) {
      const start = performance.now();
      compare(source, html, REPO);
      const ms = performance.now() - start;
      assert.ok(ms < 2000, `${Math.round(ms)} ms on ${JSON.stringify(unit)} with ${html.slice(0, 30)}`);
    }
  }
});
