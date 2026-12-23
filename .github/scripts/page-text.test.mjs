// Tests of the comparison between a plan and its page (D90): node --test ".github/scripts/*.test.mjs"
//
// page-text.fixtures.json has what GitHub's own renderer answered on December 23, 2026
// for each source, as `render` in draft-plan.mjs asks for it (`POST /markdown`, mode
// `gfm`, this repository as context), without the `data-run-id` of formulas. So these
// tests say how GitHub reads each form, not how we think it does.
import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { changed, compare, misleading } from "./page-text.mjs";

const { hidden, shown, changes } = JSON.parse(readFileSync(new URL("./page-text.fixtures.json", import.meta.url), "utf8"));
const page = (html) => `<p dir="auto">${html}</p>`;

test("the fixtures cover the forms that matter", () => {
  const names = (list) => list.map(({ name }) => name);
  for (const name of ["numbersInstruction", "numbersOfList", "languagesHidden", "codeDefinition", "paidInPlace", "spacesInCode", "comment", "titledDefinition", "definition", "linkTitle", "refLink", "linkBrackets", "linkAngles", "linkEscape", "linkParenthesis", "linkBacktick", "imageAlt", "attribute", "rp", "details", "entityZeroWidth", "falseFence", "tableCell", "issueQuery"]) assert.ok(names(hidden).includes(name), name);
  for (const name of ["warningSign", "numbers", "marksInCode", "comment", "nested", "quoteFence", "issue", "commit", "links", "linksInCode"]) assert.ok(names(shown).includes(name), name);
  for (const name of ["placeholder", "linkAddress", "relativeLink", "linkUp", "linkPlaces", "linkAndCode", "linkMention", "linkAndPlaceholder"]) assert.ok(names(changes).includes(name), name);
});

for (const { name, source, html } of hidden) {
  test(`compare: refuses what the page does not show as it is: ${name}`, () => {
    const { unseen, changes: found } = compare(source, html);
    assert.match(unseen ?? "", /^(?:the page (?:does not show|has) "|there is an invisible character$)/);
    assert.ok(!unseen.includes("\n"), "one line for the log");
    assert.deepEqual(found, [], "and nothing says how to write it");
  });
}

for (const { name, source, html } of shown) {
  test(`compare: accepts what the page shows: ${name}`, () => {
    assert.deepEqual(compare(source, html), { unseen: null, changes: [] });
  });
}

// `after` is what those changes make of the source, and `page` what GitHub answered to it.
for (const { name, source, html, after, page: shows } of changes) {
  test(`compare: says how to write what the page leaves out, and then the page shows it: ${name}`, () => {
    const { unseen, changes: found } = compare(source, html);
    assert.match(unseen, /^the page does not show "/);
    assert.equal(changed(source, found), after);
    assert.deepEqual(compare(after, shows), { unseen: null, changes: [] });
  });
}

test("compare: only what the page leaves out is written another way, with every address in code", () => {
  const found = (name) => {
    const { source, html } = changes.find((fixture) => fixture.name === name);
    return compare(source, html).changes.map(({ was, now }) => [was, now]);
  };
  assert.deepEqual(found("placeholder"), [["<this issue>", "\\<this issue>"], ["<String>", "\\<String>"], ["<id>", "\\<id>"]], "not the one in backticks");
  assert.deepEqual(found("linkAndCode"), [["[the guide](docs/building.md)", "the guide (`docs/building.md`)"], ["[the rest](docs/releasing.md)", "the rest (`docs/releasing.md`)"]], "not the ones in code");
  assert.deepEqual(found("linkAndPlaceholder"), [["<id>", "\\<id>"], ["[`<id>.md`](docs/tasks.md)", "`<id>.md` (`docs/tasks.md`)"], ["<name>", "\\<name>"]]);
  assert.equal(changed("nothing to change", []), "nothing to change");
});

test("compare: a placeholder with something else missing is not the only problem", () => {
  const { unseen, changes: found } = compare("Closes #<this issue>. <!-- run this first -->", page("Closes #. "));
  assert.match(unseen, /run this first/);
  assert.deepEqual(found, []);
});

test("compare: an invisible character is refused, though the page has it too", () => {
  for (const character of ["\u200B", "\u00AD", "\u202E", "\u{E0041}"]) {
    assert.equal(compare(`Shown${character} too.`, page(`Shown${character} too.`)).unseen, "there is an invisible character");
  }
});

// The page has all of these as they are, so only their being in the source refuses them.
const refuses = (text, code) => {
  assert.match(compare(text, page(text)).unseen ?? "", new RegExp(`^there is a control character or one that can pass for another, U\\+${code}, after "[^\n]*"$`), JSON.stringify(text));
  assert.equal(misleading(text), compare(text, page(text)).unseen, "the title is read the same way");
};

test("compare: a letter that can pass for a Latin one is refused in prose, in code and in an address", () => {
  refuses("curl https://g\u0456thub.com/x", "0456");
  refuses("`npm install r\u0435act`", "0435");
  refuses("```sh\nnpm test -- \u0430ll\n```", "0430");
  refuses("See [the docs](https://docs.rs/\u0441pal).", "0441");
  const alike = {
    "Greek": "\u03BF", "Armenian": "\u0585", "Cherokee": "\u13AA", "Coptic": "\u2C9F", "Lisu": "\uA4F2", "Hebrew": "\u05D5", "Chinese": "\u4E28", "Deseret": "\u{1042C}",
    "full-width": "\uFF47", "mathematical": "\u{1D5BA}", "script": "\u2113", "a Roman numeral": "\u217C", "a ligature": "\uFB01", "the Kelvin sign": "\u212A",
    "a dotless i": "\u0131", "a script g": "\u0261", "a small capital": "\u1D0F", "a dot under it": "\u1ECB", "a click": "\u01C3", "a modifier": "\u02B0", "a dot over an i": "\u0307",
    "a full-width digit": "\uFF11", "a mathematical digit": "\u{1D7CE}", "an Arabic digit": "\u0661",
    // Neither letters nor digits: signs of other scripts, and characters of none.
    "Hebrew's hyphen": "\u05BE", "Hanunoo's slash": "\u1735", "a stroke of Chinese": "\u31D2", "a radical of Yi": "\uA4A8", "unassigned, drawn as a space": "\u181A", "private": "\uF8FF",
  };
  for (const letter of Object.values(alike)) refuses(`Run gi${letter}thub.`, letter.codePointAt(0).toString(16).toUpperCase().padStart(4, "0"));
});

test("compare: in an address, a symbol that can pass for the slash after its host is refused", () => {
  for (const [host, code] of [["github.com\u2215x.example.com", "2215"], ["github.com\u2044x.example.com/a", "2044"], ["e\u00D7ample.com", "00D7"], ["gith\u212Eb.com", "212E"], ["g\u00EDthub.com", "00ED"], ["me@github.com\u2571x.example.com", "2571"], ["\u2026\u2215x.example.com", "2215"]]) refuses(`curl https://${host}`, code);
  // Without `://`, curl goes to the same place.
  for (const address of ["github.com", "docs.github.com:443", "git@github.com", "https:///github.com", "https:/localhost", "https:/\\/localhost", "**https:**//github.com", `https://${"a".repeat(250)}`]) refuses(`curl ${address}\u2215x.example.com/a`, "2215");
  // After the host it is as anywhere else, and so is what joins an address or a file to a text.
  for (const text of ["https://docs.rs/caf\u00E9?a=\u2192", "https://docs.rs \u2215 a", "(https://docs.rs)\u2215a", "`https://docs.rs`\u2215a", "\"https://docs.rs\"\u2215a", "<https://docs.rs>\u2215a", "https://docs.rs?\u2215", "https://docs.rs#\u2215", "https://\u2026/v1", "https://docs.rs\u2014a", "app.ts\u2013the window", "a.ts\u2192b.ts", "app.ts\u2026", "fin.Despu\u00E9s", "0.5\u00D72", "16\u00D79"]) assert.equal(misleading(text), null, text);
});

test("compare: a control character is refused, though the page has it too; a tab and a line break are not", () => {
  const codes = Array.from({ length: 0xa0 }, (_, code) => code).filter((code) => (code < 0x20 || code > 0x7e) && code !== 9 && code !== 10);
  assert.equal(codes.length, 63);
  // And what else is drawn as a space, or as nothing.
  for (const code of [...codes, 0x2028, 0x2029, 0xfffc]) refuses(`Run${String.fromCodePoint(code)} this.`, code.toString(16).toUpperCase().padStart(4, "0"));
  assert.equal(compare("One\ttwo\nthree\r\nfour.", page("One\ttwo\nthree\nfour.")).unseen, null);
});

test("misleading: nothing in what the app says in English, Spanish and Catalan, nor in the signs that plans use", () => {
  for (const language of ["en", "es", "ca"]) assert.equal(misleading(readFileSync(new URL(`../../src/i18n/locales/${language}.json`, import.meta.url), "utf8")), null, language);
  const signs = "\u2192 \u2194 \u2026 \u2014 \u2013 \u00B7 \u2022 \u00D7 \u2265 \u2212 \u20AC \u2122 \u00AB\u00BB \u201C\u201D \u2318\u2325\u21E7 \u2713 \u24D8 \u25CF \u251C\u2500 ";
  const emoji = "\u2705 \u26A0\uFE0F \u2764\uFE0E 1\uFE0F\u20E3 \u{1F44D}\u{1F3FD} \u{1F1EA}\u{1F1F8} \u{1F468}\u200D\u{1F469}\u200D\u{1F467} \u{1F5C2}\uFE0F 10\u202Fs";
  assert.equal(misleading(signs + emoji), null);
});

test("compare: a list's number may be its own or the first one, never another", () => {
  const list = (html, ...numbers) => compare(numbers.map((number, i) => `${number}. ${"abc"[i]}`).join("\n"), `${html}\n<li>a</li>\n<li>b</li>\n<li>c</li>\n</ol>`).unseen;
  assert.equal(list("<ol>", 1, 2, 3), null);
  assert.equal(list("<ol>", 1, 1, 1), null);
  assert.equal(list('<ol start="7">', 7, 8, 9), null);
  assert.equal(list('<ol start="7">', 7, 7, 7), null);
  for (const numbers of [[1, 2, 4], [1, 3, 3], [1, 2, "03"], ["01", 2, 3], [7, 8, 9]]) assert.ok(list("<ol>", ...numbers), numbers.join());
  assert.ok(compare("1. a\n2. b", "<ul>\n<li>a</li>\n<li>b</li>\n</ul>").unseen, "bullets have no number");
  assert.ok(compare("a\n2. b", page("a b")).unseen, "nor has a paragraph");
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
    assert.equal(compare(source, shows).unseen, null, source);
    assert.ok(compare(source, lacks).unseen, source);
  }
  // Without a box on the page, a ticked one is not there; with one, the source has to tick it.
  assert.ok(compare("- [ ] a", `<ul><li>${box} a</li></ul>`).unseen);
});

test("compare: a line of code has no text after more than 40 columns of space", () => {
  const code = (text) => compare(`\`\`\`\n${text}\n\`\`\``, `<pre><code>${text}\n</code></pre>`).unseen;
  for (const gap of [" ".repeat(40), "\t".repeat(5), `${" ".repeat(41)}\n`, "\n".repeat(60), `${" ".repeat(30)}\n${" ".repeat(30)}`]) assert.equal(code(`a${gap}b`), null, JSON.stringify(gap));
  for (const gap of [" ".repeat(41), `${"\t".repeat(5)} `, "\u00A0".repeat(41), `${" ".repeat(20)}\u3000${" ".repeat(20)}`, `\n${" ".repeat(41)}`]) assert.match(code(`a${gap}b`), /columns of space in a line of code, and then: b"$/, JSON.stringify(gap));
  assert.ok(code(`${" ".repeat(41)}b`), "at the start too");
  // The colours of the code do not split a gap.
  const colours = `<pre>a<span> ${" ".repeat(20)}</span>${" ".repeat(20)}<span>b</span></pre>`;
  assert.ok(compare(`\`\`\`\na${" ".repeat(41)}b\n\`\`\``, colours).unseen);
  // Out of a block of code, spaces are one, and a line wraps.
  assert.equal(compare(`a${" ".repeat(60)}b`, page(`a${" ".repeat(60)}b`)).unseen, null);
});

test("compare: what looks like the start or the end of a comment, written with a backslash, is on the page", () => {
  assert.equal(compare("Write <\\!-- a --\\>, [b]\\: c.", page("Write &lt;!-- a --&gt;, [b]: c.")).unseen, null);
});

test("compare: a page that says less, more or something else, or that cannot be read", () => {
  assert.equal(compare("One two.", page("One two.")).unseen, null);
  for (const html of ["", page("One"), page("One two three."), page("Two one."), page("One tw0."), "<p>One two.<!-- x --></p>", "One < two.", page('One two.<img alt="">')]) {
    assert.ok(compare("One two.", html).unseen, html);
  }
});

test("compare: only the languages it knows may go unshown", () => {
  const block = (language) => [`\`\`\`${language}\nlet a;\n\`\`\``, '<pre class="notranslate"><code class="notranslate">let a;\n</code></pre>'];
  assert.equal(compare(...block("rust")).unseen, null);
  assert.equal(compare(...block("TSX")).unseen, null);
  for (const language of ["ignore", "rust ignore", "mermaid", "math"]) assert.ok(compare(...block(language)).unseen, language);
});

// The longest body, and a bound far over what each one takes (a tenth of a second here).
test("compare: time stays short on a source made to have many ways to match", () => {
  const LENGTH = 60_000;
  const escaped = (text) => text.replaceAll("&", "&amp;").replaceAll("<", "&lt;").replaceAll(">", "&gt;");
  for (const unit of ["1. ", "\t1) a\n", "<!-", "-->", "?>", "]:", "]\\", "&amp;", "```sh\n<br>\n- [x] a\n", "1.\n", "<a>", "<a a>\n", "&lt;", "<br>", "- [x] \n", "`", "```sh\n", "[1](", "[1](1) ", "[1](1", "[`", "[", "1](", "://\u00B7", "\u00B7", "x.a\u00B7", "x.a", "[`<a>`](1) ", " ", "> ", "1"]) {
    const source = unit.repeat(LENGTH / unit.length);
    const items = `<ol>${"<li></li>".repeat(5000)}</ol>`;
    for (const html of [items, page("&lt;".repeat(LENGTH / 2)), page("<br>".repeat(10_000)), `<pre>${escaped(source)}</pre>`, "<pre></pre>".repeat(5000), page(escaped(source)), page("1".repeat(LENGTH / 2)), page(""), "<a>".repeat(LENGTH / 3), '<a href="1">1</a>'.repeat(3000)]) {
      const start = performance.now();
      compare(source, html);
      const ms = performance.now() - start;
      assert.ok(ms < 2000, `${Math.round(ms)} ms on ${JSON.stringify(unit)} with ${html.slice(0, 30)}`);
    }
  }
});
