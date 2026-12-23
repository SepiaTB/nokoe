import { fireEvent, render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, describe, expect, it, vi } from "vitest";
import { Tooltip } from "./Tooltip";

function renderTooltip(note?: string) {
  render(
    <>
      <Tooltip title="Grade: B" text="What it means." note={note}>
        <span tabIndex={0} role="img" aria-label="Grade: B">
          B
        </span>
      </Tooltip>
      <button>Elsewhere</button>
    </>,
  );
  return { user: userEvent.setup(), element: screen.getByRole("img", { name: "Grade: B" }) };
}

describe("Tooltip", () => {
  afterEach(() => {
    vi.restoreAllMocks();
  });

  it("shows at once on hover, with its title, text and note, and hides when the pointer leaves", async () => {
    const { user, element } = renderTooltip("A note.");
    expect(screen.queryByRole("tooltip")).not.toBeInTheDocument();

    await user.hover(element);
    // No delay: it is there as soon as the pointer is.
    const tip = screen.getByRole("tooltip");
    expect(tip).toHaveTextContent("Grade: B");
    expect(tip).toHaveTextContent("What it means.");
    expect(tip).toHaveTextContent("A note.");

    await user.unhover(element);
    expect(screen.queryByRole("tooltip")).not.toBeInTheDocument();
  });

  it("hides on Escape when the pointer opened it, until the pointer comes back", async () => {
    const { user, element } = renderTooltip();

    await user.hover(element);
    await user.keyboard("{Escape}");
    expect(screen.queryByRole("tooltip")).not.toBeInTheDocument();

    await user.unhover(element);
    await user.hover(element);
    expect(screen.getByRole("tooltip")).toBeInTheDocument();
  });

  it("stays open while the pointer is over the element or the element has the focus", async () => {
    const { user, element } = renderTooltip();

    await user.tab();
    await user.hover(element);
    await user.unhover(element);
    // Still focused.
    expect(screen.getByRole("tooltip")).toBeInTheDocument();

    await user.hover(element);
    await user.tab();
    // The focus left, but the pointer is still over it.
    expect(screen.getByRole("button", { name: "Elsewhere" })).toHaveFocus();
    expect(screen.getByRole("tooltip")).toBeInTheDocument();

    await user.unhover(element);
    expect(screen.queryByRole("tooltip")).not.toBeInTheDocument();
  });

  it("shows on keyboard focus, and hides on Escape and when the focus leaves", async () => {
    const { user, element } = renderTooltip();

    await user.tab();
    expect(element).toHaveFocus();
    expect(screen.getByRole("tooltip")).toHaveTextContent("What it means.");

    await user.keyboard("{Escape}");
    expect(screen.queryByRole("tooltip")).not.toBeInTheDocument();
    expect(element).toHaveFocus();

    await user.tab();
    await user.tab({ shift: true });
    expect(screen.getByRole("tooltip")).toBeInTheDocument();
    await user.tab();
    expect(screen.getByRole("button", { name: "Elsewhere" })).toHaveFocus();
    expect(screen.queryByRole("tooltip")).not.toBeInTheDocument();
  });

  it("describes its element with the text and the note, not the title, even while hidden", () => {
    const { element } = renderTooltip("A note.");

    expect(screen.queryByRole("tooltip")).not.toBeInTheDocument();
    expect(element).toHaveAccessibleDescription("What it means. A note.");
  });

  it("without a note, describes its element with the text alone", () => {
    const { element } = renderTooltip();

    expect(element).toHaveAccessibleDescription("What it means.");
  });

  it("shows one tooltip at a time: one that opens hides the one that was open", async () => {
    render(
      <>
        <Tooltip text="First.">
          <span tabIndex={0} role="img" aria-label="First">
            1
          </span>
        </Tooltip>
        <Tooltip text="Second.">
          <span tabIndex={0} role="img" aria-label="Second">
            2
          </span>
        </Tooltip>
      </>,
    );
    const user = userEvent.setup();
    const first = screen.getByRole("img", { name: "First" });
    const second = screen.getByRole("img", { name: "Second" });

    // A click focuses the first one, so its tooltip would stay while the pointer moves on.
    await user.click(first);
    expect(screen.getByRole("tooltip")).toHaveTextContent("First.");
    await user.hover(second);
    expect(screen.getAllByRole("tooltip")).toHaveLength(1);
    expect(screen.getByRole("tooltip")).toHaveTextContent("Second.");

    // The first one was hidden as Escape hides it: it comes back with the pointer.
    await user.unhover(second);
    expect(screen.queryByRole("tooltip")).not.toBeInTheDocument();
    await user.hover(first);
    expect(screen.getByRole("tooltip")).toHaveTextContent("First.");
  });

  it("goes above its element, below it when there is no room, stays inside the window and follows a scroll", async () => {
    // jsdom has no layout: the tooltip measures 200 x 50, and the element is wherever `box` says.
    vi.spyOn(HTMLElement.prototype, "offsetWidth", "get").mockReturnValue(200);
    vi.spyOn(HTMLElement.prototype, "offsetHeight", "get").mockReturnValue(50);
    const { user, element } = renderTooltip();
    let box = { top: 300, left: 400 };
    vi.spyOn(element.parentElement!, "getBoundingClientRect").mockImplementation(
      () =>
        ({ ...box, x: box.left, y: box.top, width: 40, height: 20, right: box.left + 40, bottom: box.top + 20 }) as DOMRect,
    );
    const shownAt = async (where: typeof box) => {
      box = where;
      await user.hover(element);
      const tip = screen.getByRole("tooltip");
      return { top: tip.style.top, left: tip.style.left, unhover: () => user.unhover(element) };
    };

    // Centered above it, 6 px away.
    let tip = await shownAt({ top: 300, left: 400 });
    expect(tip).toMatchObject({ top: "244px", left: "320px" });
    await tip.unhover();
    // No room above: below it.
    tip = await shownAt({ top: 20, left: 400 });
    expect(tip).toMatchObject({ top: "46px", left: "320px" });
    await tip.unhover();
    // Near the edges (the window is 1024 px wide): 8 px inside them.
    tip = await shownAt({ top: 300, left: 990 });
    expect(tip.left).toBe("816px");
    await tip.unhover();
    tip = await shownAt({ top: 300, left: 0 });
    expect(tip.left).toBe("8px");

    // A scroll moves the element: the tooltip goes with it and stays open.
    box = { top: 200, left: 400 };
    fireEvent.scroll(element);
    expect(screen.getByRole("tooltip")).toHaveStyle({ top: "144px", left: "320px" });
  });
});
