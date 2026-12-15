import { classHighlighter, highlightCode } from "@lezer/highlight";
import { useEffect, useState } from "react";
import { languageForFence } from "@/shared/lib/codemirror/setup";

/** The longest code highlighted: its tokens are one element each. A longer one shows plain. */
const MAX_HIGHLIGHTED_LENGTH = 50_000;

interface Token {
  text: string;
  classes: string;
}

/** Splits `code` into highlighted tokens with the language's Lezer parser (`tok-*` classes). */
async function tokenize(code: string, language: string): Promise<Token[][] | null> {
  const description = languageForFence(language);
  if (!description || code.length > MAX_HIGHLIGHTED_LENGTH) return null;
  const support = await description.load();
  const tree = support.language.parser.parse(code);
  const lines: Token[][] = [[]];
  highlightCode(
    code,
    tree,
    classHighlighter,
    (text, classes) => {
      lines.at(-1)?.push({ text, classes });
    },
    () => {
      lines.push([]);
    },
  );
  return lines;
}

/**
 * A fenced code block highlighted with the same `tok-*` classes (and colors) as the editor. Plain
 * until the language loads; stays plain for unknown languages and long code.
 */
export function HighlightedCode({ code, language }: { code: string; language: string }) {
  const [lines, setLines] = useState<{ code: string; tokens: Token[][] } | null>(null);

  useEffect(() => {
    let cancelled = false;
    tokenize(code, language).then(
      (tokens) => {
        if (!cancelled && tokens) setLines({ code, tokens });
      },
      (error: unknown) => {
        console.warn("cannot highlight a code block", error);
      },
    );
    return () => {
      cancelled = true;
    };
  }, [code, language]);

  if (lines?.code !== code) return <code className={`language-${language}`}>{code}</code>;
  return (
    <code className={`language-${language}`}>
      {lines.tokens.map((line, index) => (
        // Lines and tokens never reorder: the index is their identity.
        <span key={index}>
          {index > 0 && "\n"}
          {line.map((token, at) =>
            token.classes ? (
              <span key={at} className={token.classes}>
                {token.text}
              </span>
            ) : (
              token.text
            ),
          )}
        </span>
      ))}
    </code>
  );
}
