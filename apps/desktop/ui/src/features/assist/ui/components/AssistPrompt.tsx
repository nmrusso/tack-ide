import { useEffect, useId, useLayoutEffect, useRef, useState, type KeyboardEvent } from "react";
import { useTranslation } from "react-i18next";
import * as api from "@/features/assist/adapters/assistApi";
import { useAssistStore, type AssistSession } from "@/features/assist/ui/stores/assistStore";
import { activeMention, completeMention, type ActiveMention } from "@/features/assist/domain/mentions";
import { useDebouncedRequest } from "@/shared/hooks/useDebouncedRequest";
import { cn } from "@/shared/lib/utils";
import { matchesShortcut, useShortcutTitle } from "@/shared/shortcuts";
import { Button } from "@/shared/ui/atoms/button";

/** Typing settles for this long before the project is searched for a mention. */
const MENTION_DEBOUNCE_MS = 80;

/** The files matching the mention being typed (none for an empty query), searched under `root`. */
function useMentionCandidates(root: string, mention: ActiveMention | null): string[] {
  const query = mention?.query ?? "";
  const found = useDebouncedRequest(
    query ? JSON.stringify([root, query]) : null,
    () =>
      api.findMentionCandidates(root, query).catch((error: unknown) => {
        console.warn("cannot search files to mention", error);
        return [];
      }),
    MENTION_DEBOUNCE_MS,
  );
  return found.status === "ready" ? found.data : [];
}

/**
 * The instruction field: takes the keyboard when it shows; `Enter` sends (`Shift+Enter` is a new
 * line); `@` completes paths of the project (arrows move, `Enter` or `Tab` picks, `Esc` closes the
 * list).
 */
export function AssistPrompt({ session }: { session: AssistSession }) {
  const { t } = useTranslation();
  const sendTitle = useShortcutTitle(t("assist.prompt.send"), "assist.send");
  const listId = useId();
  const fieldRef = useRef<HTMLTextAreaElement>(null);
  const [mention, setMention] = useState<ActiveMention | null>(null);
  const [dismissed, setDismissed] = useState<number | null>(null);
  const [active, setActive] = useState(0);
  const pendingCaret = useRef<number | null>(null);
  const { path, root, draft } = session;
  const paths = useMentionCandidates(root, mention);
  const listOpen = mention !== null && dismissed !== mention.start && paths.length > 0;
  const activeIndex = Math.min(active, Math.max(0, paths.length - 1));

  useEffect(() => {
    const field = fieldRef.current;
    if (!field) return;
    field.focus();
    field.setSelectionRange(field.value.length, field.value.length);
  }, []);

  useLayoutEffect(() => {
    const caret = pendingCaret.current;
    if (caret === null || !fieldRef.current) return;
    pendingCaret.current = null;
    fieldRef.current.setSelectionRange(caret, caret);
  }, [draft]);

  const track = (field: HTMLTextAreaElement) => {
    const next = activeMention(field.value, field.selectionStart);
    setMention((current) => (current?.start === next?.start && current?.query === next?.query ? current : next));
    if (next?.query !== mention?.query) setActive(0);
  };

  const pick = (picked: string) => {
    const field = fieldRef.current;
    if (!field || !mention) return;
    const completed = completeMention(field.value, mention, field.selectionStart, picked);
    pendingCaret.current = completed.caret;
    setMention(null);
    useAssistStore.getState().setDraft(path, completed.text);
  };

  const send = () => {
    void useAssistStore.getState().send(path);
  };

  const onKeyDown = (event: KeyboardEvent<HTMLTextAreaElement>) => {
    const native = event.nativeEvent;
    if (native.isComposing) return;
    const claim = () => {
      event.preventDefault();
      event.stopPropagation();
    };
    if (listOpen) {
      const picked = paths[activeIndex];
      if (event.key === "ArrowDown" || event.key === "ArrowUp") {
        claim();
        const step = event.key === "ArrowDown" ? 1 : -1;
        setActive((activeIndex + step + paths.length) % paths.length);
        return;
      }
      if ((event.key === "Enter" || event.key === "Tab") && !event.shiftKey && picked !== undefined) {
        claim();
        pick(picked);
        return;
      }
      if (event.key === "Escape") {
        claim();
        setDismissed(mention.start);
        return;
      }
    }
    if (matchesShortcut("assist.send", native)) {
      claim();
      send();
    }
  };

  const placeholder = session.mode === "edit" ? t("assist.prompt.editPlaceholder") : t("assist.prompt.askPlaceholder");
  return (
    <div className="flex flex-col gap-1.5">
      <div className="relative">
        <textarea
          ref={fieldRef}
          aria-label={t("assist.prompt.label")}
          aria-autocomplete="list"
          aria-controls={listOpen ? listId : undefined}
          aria-activedescendant={listOpen ? `${listId}-${activeIndex}` : undefined}
          value={draft}
          rows={2}
          placeholder={placeholder}
          spellCheck={false}
          onChange={(event) => {
            useAssistStore.getState().setDraft(path, event.target.value);
            track(event.target);
          }}
          onSelect={(event) => {
            track(event.currentTarget);
          }}
          onKeyDown={onKeyDown}
          className="w-full resize-y rounded-md border border-input bg-background px-2 py-1.5 font-sans text-xs text-foreground outline-none placeholder:text-muted-foreground focus-visible:border-ring focus-visible:ring-2 focus-visible:ring-ring/50"
        />
        {listOpen && (
          <ul
            id={listId}
            role="listbox"
            aria-label={t("assist.mentions.label")}
            className="absolute inset-x-0 top-full z-10 mt-0.5 max-h-48 overflow-auto rounded-md border border-border bg-popover py-1 text-popover-foreground shadow-md"
          >
            {paths.map((candidate, index) => (
              <li
                key={candidate}
                id={`${listId}-${index}`}
                role="option"
                aria-selected={index === activeIndex}
                onMouseDown={(event) => {
                  // Keep the keyboard in the field.
                  event.preventDefault();
                  pick(candidate);
                }}
                className={cn(
                  "cursor-pointer truncate px-2 py-0.5 font-mono text-[11px]",
                  index === activeIndex && "bg-accent text-accent-foreground",
                )}
              >
                {candidate}
              </li>
            ))}
          </ul>
        )}
      </div>
      <div className="flex justify-end">
        <Button
          size="xs"
          disabled={!draft.trim()}
          title={sendTitle}
          onClick={send}
        >
          {t("assist.prompt.send")}
        </Button>
      </div>
    </div>
  );
}
