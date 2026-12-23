import { act, render, screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { describe, expect, it } from "vitest";
import { languageName } from "../format";
import { core } from "../test/core";
import { settings as defaults } from "../test/fixtures";
import type { SpeechModelInfo } from "../types";
import { ModelsView } from "./ModelsView";

const model = (overrides: Partial<SpeechModelInfo>): SpeechModelInfo => ({
  id: "x",
  name: "X",
  description: "",
  engine: "whisper",
  grades: [],
  languages: ["es", "en", "ca"],
  speed: 3,
  sizeBytes: 500_000_000,
  downloaded: false,
  available: true,
  cpuOnly: false,
  tag: null,
  ...overrides,
});

// Parakeet is downloaded ("On this Mac"); Turbo is not, and knows every language the tests
// pick ("For your languages"). Each grade shown differs from the others, so a tooltip wired
// to the wrong language, model or letter shows another text. Turbo's English "C" is never
// shown (English is not picked): a tooltip that reads the wrong grade shows C's meaning.
const PARAKEET = model({
  id: "parakeet-v3",
  name: "Parakeet v3",
  engine: "parakeet",
  languages: ["es", "en"],
  grades: [
    { language: "es", grade: "A+" },
    { language: "en", grade: "A-" },
    { language: "ca", grade: "—" },
  ],
  speed: 4,
  downloaded: true,
});
const TURBO = model({
  id: "whisper-large-v3-turbo",
  name: "Whisper Large v3 Turbo",
  languages: ["es", "en", "ca", "eu"],
  grades: [
    { language: "es", grade: "A-" },
    { language: "en", grade: "C" },
    { language: "ca", grade: "B+" },
  ],
  speed: 1,
  cpuOnly: true,
});

const A = "Very few mistakes: your words usually come out as they were said.";
const B = "Some mistakes: expect to fix a word here and there.";
const C = "Frequent mistakes: some details may get lost.";
const D = "Many mistakes: check the transcript and correct it.";
const KNOWN = "This model knows this language, but it is not graded in it.";
const NONE = "This model doesn't know this language: what is said in it comes out wrong.";
const ESTIMATE = "A rough estimate from published results.";
const MAC = "Speed on a Mac with Apple Silicon. Other computers may be slower.";
const CPU = "Speed on a Mac with Apple Silicon. Here it uses the CPU, so it is much slower, especially live.";
const VERY_FAST =
  "Live, each sentence appears almost as soon as it is said. Imports take a small fraction of the audio's length.";
const FAST = "Live, each sentence appears a moment after it is said. Imports take much less time than the audio lasts.";
const MODERATE = "Live, sentences appear after a short wait, without falling behind. Imports take a while.";
const SLOW =
  "Live, sentences appear after a wait, and the transcript can fall behind when people talk without pauses; nothing is lost, it catches up later. Imports take a long time.";

function setup(languages: string[], models: SpeechModelInfo[] = [PARAKEET, TURBO]) {
  core.on("list_speech_models", models).on("get_settings", { ...defaults, languages });
  render(<ModelsView />);
  return userEvent.setup();
}

async function rows() {
  const parakeet = await screen.findByRole("region", { name: "On this Mac" });
  return { parakeet, turbo: screen.getByRole("region", { name: "For your languages" }) };
}

describe("Model grades and speed", () => {
  it("explains each grade with the meaning of its own letter", async () => {
    const user = setup(["es", "ca", "eu"]);
    const { parakeet, turbo } = await rows();

    const catalan = within(turbo).getByRole("img", { name: `${languageName("ca")}: B+` });
    await user.hover(catalan);
    const tip = screen.getByRole("tooltip");
    expect(tip).toHaveTextContent(`${languageName("ca")}: B+`);
    expect(tip).toHaveTextContent(B);
    expect(tip).toHaveTextContent(ESTIMATE);
    expect(tip).not.toHaveTextContent(A);
    expect(tip).not.toHaveTextContent(C);
    await user.unhover(catalan);
    expect(screen.queryByRole("tooltip")).not.toBeInTheDocument();

    await user.hover(within(turbo).getByRole("img", { name: `${languageName("es")}: A-` }));
    expect(screen.getByRole("tooltip")).toHaveTextContent(A);

    await user.hover(within(parakeet).getByRole("img", { name: `${languageName("ca")}: doesn't know it` }));
    expect(screen.getByRole("tooltip")).toHaveTextContent(NONE);
    expect(screen.getByRole("tooltip")).not.toHaveTextContent(ESTIMATE);
  });

  it("tells a language the model knows but is not graded in from one it does not know", async () => {
    setup(["es", "ca", "eu"]);
    const { parakeet, turbo } = await rows();

    // Without hovering: what a screen reader reads when the grade gets the focus.
    const known = within(turbo).getByRole("img", { name: `${languageName("eu")}: knows it, not graded` });
    const unknown = within(parakeet).getByRole("img", { name: `${languageName("ca")}: doesn't know it` });
    const graded = within(turbo).getByRole("img", { name: `${languageName("ca")}: B+` });
    expect(known).toHaveAccessibleDescription(KNOWN);
    expect(within(parakeet).getByRole("img", { name: `${languageName("eu")}: doesn't know it` })).toHaveAccessibleDescription(NONE);
    expect(unknown).toHaveAccessibleDescription(NONE);
    expect(within(parakeet).getByRole("img", { name: `${languageName("es")}: A+` })).toHaveAccessibleDescription(`${A} ${ESTIMATE}`);
    expect(graded).toHaveAccessibleDescription(`${B} ${ESTIMATE}`);
    // Only "—" is greyed out, and the native tooltip is gone.
    expect(unknown).toHaveClass("grade", "none");
    expect(known).toHaveClass("grade");
    expect(known).not.toHaveClass("none");
    expect(graded).not.toHaveClass("none");
    for (const cell of [known, unknown, graded, within(turbo).getByRole("img", { name: "Speed: Slow" })]) {
      expect(cell).not.toHaveAttribute("title");
    }
  });

  it("explains a grade on keyboard focus, moves with Tab and hides on Escape", async () => {
    const user = setup(["es", "ca", "eu"]);
    const { turbo } = await rows();

    act(() => within(turbo).getByRole("img", { name: `${languageName("ca")}: B+` }).focus());
    expect(screen.getByRole("tooltip")).toHaveTextContent(B);

    await user.tab();
    expect(within(turbo).getByRole("img", { name: `${languageName("eu")}: knows it, not graded` })).toHaveFocus();
    expect(screen.getByRole("tooltip")).toHaveTextContent(KNOWN);

    await user.keyboard("{Escape}");
    expect(screen.queryByRole("tooltip")).not.toBeInTheDocument();
  });

  it("explains each model's speed, and says when it is slower on this computer", async () => {
    const user = setup(["es", "ca", "eu"]);
    const { parakeet, turbo } = await rows();

    await user.hover(within(parakeet).getByRole("img", { name: "Speed: Very fast" }));
    let tip = screen.getByRole("tooltip");
    expect(tip).toHaveTextContent("Live, each sentence appears almost as soon as it is said.");
    expect(tip).toHaveTextContent(MAC);
    expect(tip).not.toHaveTextContent(CPU);

    await user.hover(within(turbo).getByRole("img", { name: "Speed: Slow" }));
    tip = screen.getByRole("tooltip");
    expect(tip).toHaveTextContent("Speed: Slow");
    expect(tip).toHaveTextContent("Live, sentences appear after a wait,");
    expect(tip).toHaveTextContent(CPU);
    expect(tip).not.toHaveTextContent(MAC);
  });

  it("names every speed level with as many bars lit, and shows a grade the scale does not have as it is", async () => {
    const user = setup(
      ["es"],
      [
        PARAKEET,
        model({ id: "two", name: "Two", speed: 2, grades: [{ language: "es", grade: "E" }] }),
        model({ id: "three", name: "Three", speed: 3 }),
        model({ id: "zero", name: "Zero", speed: 0 }),
      ],
    );
    await screen.findByRole("region", { name: "For your languages" });

    for (const [name, bars, meaning] of [
      ["Very fast", 4, VERY_FAST],
      ["Fast", 3, FAST],
      ["Moderate", 2, MODERATE],
      ["Slow", 1, SLOW],
    ] as const) {
      const speed = screen.getByRole("img", { name: `Speed: ${name}` });
      expect(speed.querySelectorAll("i.on")).toHaveLength(bars);
      expect(speed).toHaveAccessibleDescription(`${meaning} ${MAC}`);
    }

    const unexpected = screen.getByRole("img", { name: `${languageName("es")}: E` });
    expect(unexpected).toHaveAccessibleDescription(ESTIMATE);
    expect(unexpected).not.toHaveClass("none");
    await user.hover(unexpected);
    expect(screen.getByRole("tooltip")).toHaveTextContent(`${languageName("es")}: E`);
  });

  it("the help button opens the whole scale, which closes with Escape, a click outside or Tab", async () => {
    const user = setup(["es"]);
    const help = await screen.findByRole("button", { name: "How models are graded" });
    expect(help).toHaveAttribute("aria-expanded", "false");

    expect(help).not.toHaveAttribute("aria-controls");

    await user.click(help);
    const legend = screen.getByRole("dialog", { name: "How models are graded" });
    expect(help).toHaveAttribute("aria-expanded", "true");
    expect(help).toHaveAttribute("aria-controls", legend.id);
    expect(legend).toHaveFocus();
    expect(within(legend).getByText(/not measured by Nokoe/)).toBeInTheDocument();
    // Each row pairs a mark with its own meaning: the grades, then the speeds from fastest.
    const rows = within(legend).getAllByRole("listitem");
    expect(rows).toHaveLength(10);
    for (const [i, [mark, meaning]] of [
      ["A", A],
      ["B", B],
      ["C", C],
      ["D", D],
      ["✓", KNOWN],
      ["—", NONE],
    ].entries()) {
      expect(rows[i].children[0]).toHaveTextContent(new RegExp(`^${mark}$`));
      expect(rows[i].children[1]).toHaveTextContent(meaning);
    }
    expect(rows[5].children[0]).toHaveClass("grade", "none");
    expect(rows[4].children[0]).not.toHaveClass("none");
    for (const [i, [name, bars, meaning]] of (
      [
        ["Very fast", 4, VERY_FAST],
        ["Fast", 3, FAST],
        ["Moderate", 2, MODERATE],
        ["Slow", 1, SLOW],
      ] as const
    ).entries()) {
      const row = rows[6 + i];
      expect(row.children[0].querySelectorAll("i.on")).toHaveLength(bars);
      expect(within(row).getByText(name)).toBeInTheDocument();
      expect(row.children[1]).toHaveTextContent(meaning);
    }

    await user.keyboard("{Escape}");
    expect(screen.queryByRole("dialog")).not.toBeInTheDocument();
    expect(help).toHaveAttribute("aria-expanded", "false");
    expect(help).toHaveFocus();

    await user.click(help);
    await user.click(within(screen.getByRole("dialog")).getByText(B));
    expect(screen.getByRole("dialog")).toBeInTheDocument();
    await user.click(screen.getByRole("heading", { name: "Models" }));
    expect(screen.queryByRole("dialog")).not.toBeInTheDocument();

    await user.click(help);
    await user.tab();
    expect(screen.queryByRole("dialog")).not.toBeInTheDocument();
  });
});
