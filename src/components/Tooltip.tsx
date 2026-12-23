/**
 * A tooltip for an element that shows a value (a grade, a speed). It shows at once while
 * the pointer is over the element or the element has the focus: either one keeps it open,
 * so after a click, which focuses the element, it stays until the focus leaves. Escape
 * hides it until the pointer comes back or the element gets the focus again. Its text and
 * its note are always the element's accessible description, so a screen reader reads them
 * on focus even while the tooltip is hidden; the title is not, since it repeats the
 * element's name.
 * Only one shows at a time: one that opens hides the one that was open, as Escape would
 * (a clicked grade keeps the focus, so pointing at the next one would show both, one over
 * the other).
 * It is drawn in a portal with a fixed position, above the element or below it when
 * there is no room, so the scrolling panels do not clip it.
 *
 * Modeled on Handy's `Tooltip` (https://github.com/cjpais/Handy, MIT License,
 * Copyright (c) 2025 CJ Pais).
 */
import { cloneElement, type ReactElement, useId, useLayoutEffect, useRef, useState } from "react";
import { createPortal } from "react-dom";

/** Space between the element and the tooltip, and the least space to the window's edges, in px. */
const GAP = 6;
const EDGE = 8;

/** Hides the tooltip that is open, if any: only one shows at a time. */
let hideOpen: (() => void) | null = null;

export function Tooltip({
  title,
  text,
  note,
  children,
}: {
  /** A first line in bold, usually the element's name ("Català: B+"). */
  title?: string;
  text: string;
  /** A last, quieter line. */
  note?: string;
  /** One element that can take the focus (`tabIndex={0}` or a button). It gets `aria-describedby`. */
  children: ReactElement<{ "aria-describedby"?: string }>;
}) {
  const id = useId();
  const anchor = useRef<HTMLSpanElement>(null);
  const tip = useRef<HTMLDivElement>(null);
  const [hovered, setHovered] = useState(false);
  const [focused, setFocused] = useState(false);
  const [dismissed, setDismissed] = useState(false);
  const [position, setPosition] = useState<{ top: number; left: number } | null>(null);

  const open = (hovered || focused) && !dismissed;

  useLayoutEffect(() => {
    if (!open) return;
    function place() {
      const box = anchor.current?.getBoundingClientRect();
      const bubble = tip.current;
      if (!box || !bubble) return;
      const above = box.top - GAP - bubble.offsetHeight;
      const centered = box.left + box.width / 2 - bubble.offsetWidth / 2;
      setPosition({
        top: above >= EDGE ? above : box.bottom + GAP,
        left: Math.max(EDGE, Math.min(centered, window.innerWidth - bubble.offsetWidth - EDGE)),
      });
    }
    // Wherever the focus is: a tooltip shown by the pointer hides with Escape too.
    function onKeyDown(e: KeyboardEvent) {
      if (e.key === "Escape") setDismissed(true);
    }
    const hide = () => setDismissed(true);
    hideOpen?.();
    hideOpen = hide;
    place();
    // A panel that scrolls while the tooltip is open (Tab scrolls it) takes the element along.
    window.addEventListener("scroll", place, true);
    window.addEventListener("resize", place);
    document.addEventListener("keydown", onKeyDown);
    return () => {
      if (hideOpen === hide) hideOpen = null;
      window.removeEventListener("scroll", place, true);
      window.removeEventListener("resize", place);
      document.removeEventListener("keydown", onKeyDown);
    };
  }, [open]);

  return (
    <span
      ref={anchor}
      className="tooltip-anchor"
      onMouseEnter={() => {
        setHovered(true);
        setDismissed(false);
      }}
      onMouseLeave={() => setHovered(false)}
      onFocus={() => {
        setFocused(true);
        setDismissed(false);
      }}
      onBlur={() => setFocused(false)}
    >
      {cloneElement(children, { "aria-describedby": note ? `${id}-text ${id}-note` : `${id}-text` })}
      {createPortal(
        <div ref={tip} role="tooltip" className="tooltip" hidden={!open} style={position ?? undefined}>
          {title && <strong>{title}</strong>}
          <span id={`${id}-text`}>{text}</span>
          {note && (
            <span id={`${id}-note`} className="tooltip-note">
              {note}
            </span>
          )}
        </div>,
        document.body,
      )}
    </span>
  );
}
