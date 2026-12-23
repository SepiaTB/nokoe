import { cleanup, fireEvent, render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { useState } from "react";
import { describe, expect, it, vi } from "vitest";
import i18n from "../i18n";
import { LanguagePicker, searchLanguages } from "./LanguagePicker";

const NINE = ["es", "en", "ca", "eu", "gl", "fr", "de", "it", "pt"];

function setup({ value = [] as string[], options = NINE, keepOne = false } = {}) {
  const onChange = vi.fn();
  function Harness() {
    const [chosen, setChosen] = useState(value);
    return (
      <LanguagePicker
        id="langs"
        label="Languages"
        value={chosen}
        options={options}
        keepOne={keepOne}
        onChange={(next) => {
          setChosen(next);
          onChange(next);
        }}
      />
    );
  }
  render(<Harness />);
  return { onChange, input: screen.getByRole("combobox", { name: "Languages" }), user: userEvent.setup() };
}

describe("LanguagePicker", () => {
  it.each(["catala", "CATALAN", "català", "ca"])("typing %s offers Català first, and Enter adds it", async (query) => {
    const { user, input, onChange } = setup({ value: ["es"] });

    await user.type(input, query);
    expect(screen.getAllByRole("option")[0]).toHaveTextContent(/^Català/);
    await user.keyboard("{Enter}");

    expect(onChange).toHaveBeenLastCalledWith(["es", "ca"]);
  });

  it("finds a language by its code", async () => {
    const { user, input, onChange } = setup();

    await user.type(input, "pt{Enter}");

    expect(onChange).toHaveBeenLastCalledWith(["pt"]);
  });

  it("finds a language by its name in the app language", async () => {
    await i18n.changeLanguage("es");
    const { user, input, onChange } = setup();

    await user.type(input, "aleman{Enter}");

    expect(onChange).toHaveBeenLastCalledWith(["de"]);
  });

  it("finds a language by its English name in any app language", async () => {
    await i18n.changeLanguage("ca");
    const { user, input, onChange } = setup();

    await user.type(input, "german{Enter}");

    expect(onChange).toHaveBeenLastCalledWith(["de"]);
  });

  it("knows the names whisper.cpp uses where the system's differ, and two common ones", () => {
    expect(searchLanguages("bengali", ["en", "bn"], "en")).toEqual(["bn"]);
    expect(searchLanguages("tagalog", ["en", "tl"], "en")).toEqual(["tl"]);
    expect(searchLanguages("myanmar", ["en", "my"], "en")).toEqual(["my"]);
    expect(searchLanguages("farsi", ["en", "fa"], "en")).toEqual(["fa"]);
    expect(searchLanguages("mandarin", ["en", "zh"], "en")).toEqual(["zh"]);
  });

  it("puts an exact match before a name that only starts with the text", async () => {
    // "Norwegian" is the English name of "no" and the start of "Norwegian Nynorsk" ("nn").
    const { user, input, onChange } = setup({ options: ["nn", "no"] });

    await user.type(input, "norwegian{Enter}");

    expect(onChange).toHaveBeenLastCalledWith(["no"]);
  });

  it("puts a name that starts with the text before one that only contains it", async () => {
    // "Spanish" starts with "s"; "English" only contains it.
    const { user, input, onChange } = setup({ options: ["en", "es"] });

    await user.type(input, "s{Enter}");

    expect(onChange).toHaveBeenLastCalledWith(["es"]);
  });

  it("opens on a click; the arrow keys move through the list and wrap; Enter adds; Escape closes", async () => {
    const { user, input, onChange } = setup();

    await user.click(input);
    expect(screen.getByRole("listbox", { name: "Languages to add" })).toBeInTheDocument();
    expect(screen.getAllByRole("option")).toHaveLength(9);
    expect(input).toHaveAttribute("aria-expanded", "true");
    expect(input).not.toHaveAttribute("aria-activedescendant");

    await user.keyboard("{ArrowUp}");
    expect(screen.getByRole("option", { selected: true })).toHaveTextContent(/^Português/);
    await user.keyboard("{ArrowDown}");
    const first = screen.getByRole("option", { selected: true });
    expect(first).toHaveTextContent(/^Español/);
    expect(input).toHaveAttribute("aria-activedescendant", first.id);

    await user.keyboard("{ArrowDown}{ArrowDown}{Enter}");
    expect(onChange).toHaveBeenLastCalledWith(["ca"]);
    expect(screen.queryByRole("listbox")).not.toBeInTheDocument();

    await user.keyboard("{ArrowDown}");
    expect(screen.getByRole("option", { selected: true })).toHaveTextContent(/^Español/);
    await user.keyboard("{Escape}");
    expect(screen.queryByRole("listbox")).not.toBeInTheDocument();
    expect(input).toHaveAttribute("aria-expanded", "false");
    expect(onChange).toHaveBeenCalledTimes(1);
  });

  it("highlights the first match as you type", async () => {
    const { user, input } = setup();

    await user.type(input, "cat");

    const first = screen.getByRole("option", { selected: true });
    expect(first).toHaveTextContent(/^Català/);
    expect(input).toHaveAttribute("aria-activedescendant", first.id);
  });

  it("a mouse at rest does not take the highlight when the list opens or scrolls under it; a move does", async () => {
    const { user, input } = setup();
    const rest = { clientX: 40, clientY: 90 };
    // What the browser sends the option that ends up under the mouse, though nobody moved it.
    const slideUnder = (name: RegExp) => {
      const option = screen.getByRole("option", { name });
      fireEvent.mouseOver(option, rest);
      fireEvent.mouseMove(option, rest);
    };
    const highlighted = () => screen.getByRole("option", { selected: true });

    // The mouse has not been in the window yet, so where it rests is not known.
    input.focus();
    await user.keyboard("{ArrowDown}");
    slideUnder(/^Galego/);
    expect(highlighted()).toHaveTextContent(/^Español/);

    // The arrow keys scroll the list.
    await user.keyboard("{ArrowDown}");
    slideUnder(/^Italiano/);
    expect(highlighted()).toHaveTextContent(/^English/);

    // The list opens again under it, with the first match highlighted.
    await user.keyboard("{Escape}p");
    slideUnder(/^Español/);
    expect(highlighted()).toHaveTextContent(/^Português/);

    // A real move, within the same option.
    await user.pointer({ target: screen.getByRole("option", { name: /^Español/ }), coords: { clientX: 40, clientY: 91 } });
    expect(highlighted()).toHaveTextContent(/^Español/);

    // And one straight sideways.
    await user.keyboard("{ArrowDown}");
    expect(highlighted()).toHaveTextContent(/^Português/);
    await user.pointer({ target: screen.getByRole("option", { name: /^Español/ }), coords: { clientX: 41, clientY: 91 } });
    expect(highlighted()).toHaveTextContent(/^Español/);
  });

  it("Escape closes the list and a second Escape clears the text; leaving the field does both", async () => {
    const { user, input } = setup();

    await user.type(input, "cat");
    await user.keyboard("{Escape}");
    expect(screen.queryByRole("listbox")).not.toBeInTheDocument();
    expect(input).toHaveValue("cat");
    await user.keyboard("{Escape}");
    expect(input).toHaveValue("");

    await user.type(input, "cat");
    await user.tab();
    expect(screen.queryByRole("listbox")).not.toBeInTheDocument();
    expect(input).toHaveValue("");
  });

  it("keeps the highlighted language when the chosen ones or the options change", async () => {
    const props = { id: "langs", label: "Languages", onChange: vi.fn() };
    const { rerender } = render(<LanguagePicker {...props} value={[]} options={NINE} />);
    const user = userEvent.setup();
    const input = screen.getByRole("combobox", { name: "Languages" });

    await user.click(input);
    await user.keyboard("{ArrowDown}{ArrowDown}{ArrowDown}");
    expect(screen.getByRole("option", { selected: true })).toHaveTextContent(/^Català/);

    rerender(<LanguagePicker {...props} value={["es", "en"]} options={["de", "es", "en", "ca", "eu", "gl", "fr", "it", "pt"]} />);

    const highlighted = screen.getByRole("option", { selected: true });
    expect(highlighted).toHaveTextContent(/^Català/);
    expect(input).toHaveAttribute("aria-activedescendant", highlighted.id);
  });

  it("with keepOne, the last language has no × and Backspace leaves it", async () => {
    const { user, input, onChange } = setup({ value: ["es"], keepOne: true });

    expect(screen.queryByRole("button", { name: /Español/ })).not.toBeInTheDocument();
    await user.click(input);
    await user.keyboard("{Backspace}");

    expect(onChange).not.toHaveBeenCalled();
  });

  it("shows the chosen languages as chips and leaves them out of the list; × and Backspace remove them", async () => {
    const { user, input, onChange } = setup({ value: ["es", "ca", "de"] });

    await user.click(input);
    expect(screen.getAllByRole("option")).toHaveLength(6);
    expect(screen.queryByRole("option", { name: /Català/ })).not.toBeInTheDocument();

    await user.click(screen.getByRole("button", { name: /Català/ }));
    expect(onChange).toHaveBeenLastCalledWith(["es", "de"]);

    await user.click(input);
    await user.keyboard("{Backspace}");
    expect(onChange).toHaveBeenLastCalledWith(["es"]);
  });

  it.each([
    ["Enter", "{Enter}"],
    ["Space", " "],
  ])("removing a language with %s on its × leaves the focus in the field, with the list closed", async (_, key) => {
    const { user, input, onChange } = setup({ value: ["es", "ca", "de"] });

    screen.getByRole("button", { name: /Català/ }).focus();
    await user.keyboard(key);

    expect(onChange).toHaveBeenLastCalledWith(["es", "de"]);
    expect(input).toHaveFocus();
    expect(input).toHaveAttribute("aria-expanded", "false");
    expect(screen.queryByRole("listbox")).not.toBeInTheDocument();
  });

  it("removing a language with the mouse leaves the focus in the field too, with the list closed", async () => {
    const { user, input, onChange } = setup({ value: ["es", "ca", "de"] });

    // The click gives the focus to the ×, as in Chromium, and the list was open.
    await user.click(input);
    expect(input).toHaveAttribute("aria-expanded", "true");
    await user.click(screen.getByRole("button", { name: /Català/ }));
    expect(onChange).toHaveBeenLastCalledWith(["es", "de"]);
    expect(input).toHaveFocus();
    expect(input).toHaveAttribute("aria-expanded", "false");

    // The click gives the focus to nothing, as in WebKit.
    input.blur();
    fireEvent.click(screen.getByRole("button", { name: /Deutsch/ }));
    expect(onChange).toHaveBeenLastCalledWith(["es"]);
    expect(input).toHaveFocus();
    expect(input).toHaveAttribute("aria-expanded", "false");
  });

  it("says when nothing matches, and Enter adds nothing", async () => {
    const { user, input, onChange } = setup();

    await user.type(input, "xyz{Enter}");

    expect(screen.getByRole("status")).toHaveTextContent("No language found");
    expect(screen.queryByRole("listbox")).not.toBeInTheDocument();
    expect(input).toHaveAttribute("aria-expanded", "false");
    expect(onChange).not.toHaveBeenCalled();
  });

  it("announces that nothing matches in a live region that was already there", async () => {
    const { user, input } = setup();
    const region = screen.getByRole("status");
    expect(region).toBeEmptyDOMElement();

    await user.type(input, "xyz");
    expect(region).toHaveTextContent("No language found");
    expect(screen.getByRole("status")).toBe(region);

    await user.keyboard("{Escape}");
    expect(region).toBeEmptyDOMElement();
  });

  it("says nothing when the list is empty because every language is chosen", async () => {
    const { user, input } = setup({ value: ["es", "en"], options: ["es", "en"] });

    await user.click(input);

    expect(screen.getByRole("status")).toBeEmptyDOMElement();
  });

  it("marks a language's own name with its language, but not a name in the app language", async () => {
    const { user, input } = setup({ options: ["de", "sv"] });
    // No data in Swedish: its name is the English one. A code no other test here asks for,
    // since the names are remembered.
    const supported = vi
      .spyOn(Intl.DisplayNames, "supportedLocalesOf")
      .mockImplementation((codes) => [codes].flat().map(String).filter((code) => code !== "sv"));

    await user.click(input);
    supported.mockRestore();

    expect(screen.getByText("Deutsch")).toHaveAttribute("lang", "de");
    expect(screen.getByText("Swedish")).not.toHaveAttribute("lang");
  });

  it("a chip without × has the same space on both sides", async () => {
    // Vitest leaves imported stylesheets empty, `?raw` ones too, so the file is read from disk.
    const { readFileSync } = await vi.importActual<{ readFileSync(path: string, encoding: "utf8"): string }>("node:fs");
    const style = document.createElement("style");
    style.textContent = readFileSync("src/App.css", "utf8");
    document.head.append(style);
    try {
      setup({ value: ["es"], keepOne: true });
      const alone = getComputedStyle(screen.getByText("Español"));
      expect(alone.paddingLeft).toBe("10px");
      expect(alone.paddingRight).toBe("10px");
      cleanup();
      setup({ value: ["es", "ca"], keepOne: true });
      expect(getComputedStyle(screen.getByText("Español")).paddingRight).toBe("4px");
    } finally {
      style.remove();
    }
  });

  it("adds an option on a click and keeps the focus in the field", async () => {
    const { user, input, onChange } = setup();

    await user.click(input);
    await user.click(screen.getByRole("option", { name: /Galego/ }));

    expect(onChange).toHaveBeenLastCalledWith(["gl"]);
    expect(input).toHaveFocus();
  });

  it("ignores Enter while an accent is still being composed", async () => {
    const { user, input, onChange } = setup();

    await user.type(input, "cat");
    fireEvent.keyDown(input, { key: "Enter", isComposing: true });
    fireEvent.keyDown(input, { key: "Enter", keyCode: 229 });
    expect(onChange).not.toHaveBeenCalled();

    await user.keyboard("{Enter}");
    expect(onChange).toHaveBeenLastCalledWith(["ca"]);
  });
});
