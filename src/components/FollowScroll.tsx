import { useLayoutEffect, useRef, useState, type ReactNode } from "react";

/** Distancia al final, en píxeles, que todavía cuenta como «abajo del todo». */
const BOTTOM_MARGIN = 48;

type Props = {
  /** Si es false, no sigue el final ni muestra el botón (por ejemplo, sin grabar). */
  follow: boolean;
  /** Cambia cuando llega contenido nuevo (una frase o un borrador). */
  changeKey: string;
  className?: string;
  label?: string;
  children: ReactNode;
};

/**
 * Contenedor con scroll que se comporta como un chat: mientras estás abajo del todo,
 * sigue lo último que llega. Si subes a leer, se queda donde estás y aparece «Ver lo
 * último» para volver abajo.
 */
export function FollowScroll({ follow, changeKey, className, label, children }: Props) {
  const ref = useRef<HTMLDivElement>(null);
  // Si el usuario estaba abajo antes de que llegara lo nuevo.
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
          ↓ Ver lo último
        </button>
      )}
    </div>
  );
}
