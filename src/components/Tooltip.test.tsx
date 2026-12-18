import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { describe, expect, it } from "vitest";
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
});
