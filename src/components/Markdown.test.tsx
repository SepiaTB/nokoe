import { render, screen } from "@testing-library/react";
import { describe, expect, it } from "vitest";
import { Markdown } from "./Markdown";

describe("Markdown", () => {
  it("shows the site of a link whose text hides it", () => {
    render(<Markdown text="See [the slides](https://example.net/deck?id=1)." />);
    const link = screen.getByRole("link", { name: "the slides" });
    expect(link).toHaveAttribute("title", "https://example.net/deck?id=1");
    expect(screen.getByText("(example.net)")).toBeInTheDocument();
  });

  it("does not repeat the site when the text already shows it", () => {
    render(<Markdown text="Recording at https://example.net/rec and [mail](mailto:ana@example.com)." />);
    expect(screen.getByRole("link", { name: "https://example.net/rec" })).toBeInTheDocument();
    expect(screen.queryByText(/\(example\.net\)/)).not.toBeInTheDocument();
    expect(screen.getByRole("link", { name: "mail" })).toBeInTheDocument();
  });
});
