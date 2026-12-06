import type { ReactNode } from "react";
import ReactMarkdown from "react-markdown";
import remarkGfm from "remark-gfm";

/** The text inside a link, to compare it with where the link goes. */
function plainText(node: ReactNode): string {
  if (typeof node === "string" || typeof node === "number") return String(node);
  if (Array.isArray(node)) return node.map(plainText).join("");
  return "";
}

/** The site of a web link, or nothing for other links (mail) or broken ones. */
function host(href: string | undefined): string {
  if (!href || !/^https?:\/\//i.test(href)) return "";
  try {
    return new URL(href).host;
  } catch {
    return "";
  }
}

/**
 * Renders notes as Markdown (with tables). Links open outside the app. The notes are
 * written by an AI from what was said, so a link's text can hide where it goes: the
 * site is shown next to it, unless the text already says it.
 */
export function Markdown({ text }: { text: string }) {
  return (
    <div className="markdown">
      <ReactMarkdown
        remarkPlugins={[remarkGfm]}
        components={{
          a: ({ href, children }) => {
            const site = host(href);
            const shown = site && !plainText(children).toLowerCase().includes(site.toLowerCase());
            return (
              <>
                <a href={href} title={href} target="_blank" rel="noreferrer">
                  {children}
                </a>
                {shown && <span className="link-host"> ({site})</span>}
              </>
            );
          },
        }}
      >
        {text}
      </ReactMarkdown>
    </div>
  );
}
