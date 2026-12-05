import { useLayoutEffect, useRef, useState, type ReactNode } from "react";
import { useTranslation } from "react-i18next";

/** Distance from the end, in pixels, that still counts as "at the bottom". */
const BOTTOM_MARGIN = 48;

type Props = {
  /** When false, it neither follows the end nor shows the button (for example, when not recording). */
  follow: boolean;
  /** Changes when new content arrives (a segment or a draft). */
  changeKey: string;
  className?: string;
  label?: string;
  children: ReactNode;
};

/**
 * Scrolling container that behaves like a chat: while you are at the bottom, it follows
 * the latest content. If you scroll up to read, it stays where you are and shows "Jump to
 * latest" to go back down.
 */
export function FollowScroll({ follow, changeKey, className, label, children }: Props) {
  const { t } = useTranslation();
  const ref = useRef<HTMLDivElement>(null);
  // Whether the user was at the bottom before the new content arrived.
  const stuck = useRef(true);
  const [unseen, setUnseen] = useState(false);

  function isAtBottom(el: HTMLElement) {
    return el.scrollHeight - el.scrollTop - el.clientHeight <= BOTTOM_MARGIN;
  }

  function onScroll() {
    const el = ref.current;
    if (!el) return;
    stuck.current = isAtBottom(el);
    if (stuck.current) setUnseen(false);
  }

  function toBottom() {
    const el = ref.current;
    if (!el) return;
    el.scrollTop = el.scrollHeight;
    stuck.current = true;
    setUnseen(false);
  }

  useLayoutEffect(() => {
    const el = ref.current;
    if (!follow || !el) return;
    const fits = el.scrollHeight <= el.clientHeight + BOTTOM_MARGIN;
    if (stuck.current || fits) toBottom();
    else setUnseen(true);
  }, [changeKey, follow]);

  return (
    <div className="follow-scroll">
      <div ref={ref} className={className} aria-label={label} onScroll={onScroll}>
        {children}
      </div>
      {follow && unseen && (
        <button className="jump-latest" onClick={toBottom}>
          {t("recording.jumpToLatest")}
        </button>
      )}
    </div>
  );
}
