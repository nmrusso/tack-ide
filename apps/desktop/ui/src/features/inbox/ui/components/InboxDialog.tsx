import { useMemo, useRef, type KeyboardEvent as ReactKeyboardEvent } from "react";
import { useTranslation } from "react-i18next";
import { DialogBoundary } from "@/features/layout";
import type { PendingRequest, RequestAnswer } from "@/features/inbox/domain/types";
import { inboxGroups, inboxItems, keyOf, type InboxGroup, type RequestKey } from "@/features/inbox/domain/requests";
import { useInboxStore } from "@/features/inbox/ui/stores/inboxStore";
import { useProjectsStore } from "@/features/projects";
import { sessionLabel, useSessionsStore, type SessionView } from "@/features/sessions";
import { ProviderIcon } from "@/features/providers";
import {
  isFreshPress,
  KeyHint,
  scopedShortcutFor,
  shortcutLabel,
  shortcutsByScope,
  useShortcutBindings,
  useShortcutHandler,
  useShortcutHint,
} from "@/shared/shortcuts";
import { Dialog, DialogContent } from "@/shared/ui/atoms/dialog";
import { RenderBoundary } from "@/shared/ui/atoms/render-boundary";
import { DialogTitleBar } from "@/shared/ui/molecules/dialog-title-bar";
import { goToRequest } from "../actions/inboxActions";
import { bringRequestInView } from "../hooks/drawnRequests";
import { focusPlanFeedback } from "../hooks/planFeedbackFocus";
import { InboxItem } from "./InboxItem";
import { UnshownInboxItem } from "./UnshownInboxItem";
import { useCloseToActiveSession } from "../hooks/useCloseToActiveSession";

/** Fields where a letter is text, and controls that use the arrows or Enter themselves. */
function isTypingTarget(target: EventTarget): boolean {
  if (!(target instanceof HTMLElement)) return false;
  if (target.isContentEditable) return true;
  return target.closest("input, textarea, select, [role='radio'], [role='checkbox'], [role='textbox']") !== null;
}

/**
 * The current request's keys (`A`, `D`, `Enter`, `↑↓`) while the list, not a field, has focus. Except
 * for moving, one press acts once, and only on a request the user chose: a key still down, from here
 * or from what opened the inbox, does nothing. The keys that answer also need it in front of the user:
 * drawn, and not scrolled out of `list`.
 */
function runInboxKey(
  event: ReactKeyboardEvent,
  current: PendingRequest | undefined,
  list: HTMLElement | null,
  answer: (request: PendingRequest, answer: RequestAnswer) => void,
  goTo: (request: PendingRequest) => void,
): void {
  const fresh = isFreshPress(event.nativeEvent);
  // Enter still down presses no button and sends no form; in a text area it is a new line.
  if (event.key === "Enter" && !fresh && !(event.target instanceof HTMLTextAreaElement)) {
    event.preventDefault();
    return;
  }
  if (isTypingTarget(event.target)) return;
  const id = scopedShortcutFor("inbox", event.nativeEvent);
  if (!id) return;
  // Enter on a button presses that button.
  if (id === "inbox.openSession" && event.target instanceof HTMLElement && event.target.closest("button, a")) return;
  const store = useInboxStore.getState();
  if (id === "inbox.next" || id === "inbox.previous") {
    event.preventDefault();
    store.move(id === "inbox.next" ? 1 : -1);
    return;
  }
  if (!current) return;
  event.preventDefault();
  if (!fresh) return;
  if (store.currentOrigin !== "chosen") {
    // A press too soon after an answer was not for this request; pressing on does not wear the pause out.
    if (store.settling) store.pause();
    return;
  }
  if (id === "inbox.openSession") {
    goTo(current);
    return;
  }
  if (!bringRequestInView(keyOf(current), list)) return;
  if (id === "inbox.allow" && current.kind === "permission") {
    answer(current, { kind: "allow" });
  } else if (id === "inbox.deny" && current.kind === "plan") {
    // A plan goes back with feedback: the keyboard goes to it.
    focusPlanFeedback(keyOf(current));
  } else if (id === "inbox.deny" && (current.kind === "permission" || current.kind === "question")) {
    answer(current, { kind: "deny", message: (store.denyMessages[keyOf(current)] ?? "").trim() });
  }
}

/** The inbox's keys with their effective bindings, along the bottom. */
function InboxKeys() {
  const { t } = useTranslation();
  useShortcutBindings();
  return (
    <ul aria-label={t("shortcuts.scopes.inbox")} className="flex flex-wrap gap-x-3 gap-y-1 text-[0.7rem] text-muted-foreground">
      {shortcutsByScope("inbox").map((shortcut) => (
        <li key={shortcut.id} className="flex items-center gap-1">
          <KeyHint shortcut={shortcut.id} />
          {shortcutLabel(t, shortcut)}
        </li>
      ))}
    </ul>
  );
}

/** Says the keys wait for the user to choose a request. Its line is always there: showing it moves nothing. */
function InboxNotice() {
  const { t } = useTranslation();
  const waits = useInboxStore((s) => s.current !== null && s.currentOrigin === "byItself");
  const previous = useShortcutHint("inbox.previous");
  const next = useShortcutHint("inbox.next");
  return (
    <p role="status" className="h-4 shrink-0 truncate text-xs text-warning">
      {waits && t("inbox.chooseFirst", { previous, next })}
    </p>
  );
}

type Answer = (request: PendingRequest, answer: RequestAnswer) => void;
type GoTo = (request: PendingRequest) => void;

/**
 * One session's requests under its name, provider and project. It reads only those of the session
 * (primitives), so a status tick or an activation elsewhere re-renders no request.
 */
function InboxSessionGroup({
  group,
  current,
  onAnswer,
  onGoTo,
}: {
  group: InboxGroup;
  current: RequestKey | null;
  onAnswer: Answer;
  onGoTo: GoTo;
}) {
  const { t } = useTranslation();
  const of = (s: { sessions: readonly SessionView[] }) => s.sessions.find((x) => x.id === group.sessionId);
  const provider = useSessionsStore((s) => of(s)?.provider ?? null);
  const sessionName = useSessionsStore((s) => of(s)?.name ?? null);
  const projectId = useSessionsStore((s) => of(s)?.projectId ?? null);
  const project = useProjectsStore((s) => s.projects.find((p) => p.id === projectId)?.name);
  const name = provider === null ? t("inbox.session.closed") : sessionLabel(t, { name: sessionName, provider });

  return (
    <section aria-label={name} className="flex flex-col gap-1.5">
      <h3 className="flex items-center gap-1.5 px-1 text-xs font-semibold text-muted-foreground">
        {provider !== null && <ProviderIcon provider={provider} />}
        <span className="truncate text-foreground">{name}</span>
        {project && <span className="truncate font-normal">{project}</span>}
      </h3>
      <ul className="flex flex-col gap-2">
        {group.requests.map((request) => (
          <RenderBoundary
            key={request.id}
            resetKeys={[request]}
            fallback={(retry) => (
              <UnshownInboxItem request={request} sessionName={name} isCurrent={keyOf(request) === current} onRetry={retry} onGoTo={onGoTo} />
            )}
          >
            <InboxItem
              request={request}
              sessionName={name}
              isCurrent={keyOf(request) === current}
              onAnswer={onAnswer}
              onGoTo={onGoTo}
            />
          </RenderBoundary>
        ))}
      </ul>
    </section>
  );
}

/** The requests grouped by session, the current one outlined. */
function InboxList({ onAnswer, onGoTo }: { onAnswer: Answer; onGoTo: GoTo }) {
  const { t } = useTranslation();
  const bySession = useInboxStore((s) => s.bySession);
  const current = useInboxStore((s) => s.current);
  const groups = useMemo(() => inboxGroups(bySession), [bySession]);

  if (groups.length === 0) return <p className="px-1 py-6 text-center text-sm text-muted-foreground">{t("inbox.empty")}</p>;

  return (
    <>
      {groups.map((group) => (
        <InboxSessionGroup key={group.sessionId} group={group} current={current} onAnswer={onAnswer} onGoTo={onGoTo} />
      ))}
    </>
  );
}

/**
 * The inbox (`Ctrl+Shift+A`, or the status bar's counter): every request waiting for the user, from
 * every session and subagent, answerable from here — keyboard first (`↑↓`, `A`, `D`, `Enter`). Mount
 * once, at the app's root. Closing gives the keyboard to the active session's terminal, however it
 * was opened; going to a request's session gives it to that session's terminal.
 *
 * One press answers one request the user chose (TECHNICAL.md §3.5, Inbox): while the list settles
 * after it moved, the pointer goes through it, so a click aimed at what was there presses nothing.
 */
export function InboxDialog() {
  const { t } = useTranslation();
  const isOpen = useInboxStore((s) => s.isOpen);
  const settling = useInboxStore((s) => s.settling);
  const listRef = useRef<HTMLDivElement>(null);
  const returnFocus = useCloseToActiveSession(isOpen);

  useShortcutHandler("inbox.open", () => {
    const store = useInboxStore.getState();
    if (store.isOpen) store.close();
    else store.open();
  });

  const answer = (request: PendingRequest, value: RequestAnswer) => {
    void useInboxStore
      .getState()
      .answer(request.sessionId, request.id, value)
      .then((left) => {
        // The answered item (and the button pressed) is gone: the list keeps the keyboard.
        if (left && !listRef.current?.contains(document.activeElement)) listRef.current?.focus();
      });
  };

  // The request's session's terminal takes the keyboard, not the active one's.
  const goTo = (request: PendingRequest) => {
    returnFocus.forget();
    goToRequest(request);
  };

  return (
    <Dialog
      open={isOpen}
      onOpenChange={(open) => {
        if (!open) useInboxStore.getState().close();
      }}
    >
      <DialogContent
        position="bottom-right"
        onOpenAutoFocus={(event) => {
          event.preventDefault();
          listRef.current?.focus();
        }}
        onCloseAutoFocus={returnFocus.onCloseAutoFocus}
        onPointerDown={() => {
          if (settling) useInboxStore.getState().pause();
        }}
        onKeyDown={(event) => {
          const { bySession, current } = useInboxStore.getState();
          runInboxKey(
            event,
            inboxItems(bySession).find((request) => keyOf(request) === current),
            listRef.current,
            answer,
            goTo,
          );
        }}
        className="max-h-[82vh] w-[46rem] max-w-[94vw]"
      >
        <DialogTitleBar
          title={t("inbox.title")}
          aside={<KeyHint shortcut="inbox.open" />}
          description={t("inbox.description")}
          closeLabel={t("inbox.close")}
        />
        <div
          ref={listRef}
          tabIndex={-1}
          role="group"
          aria-label={t("inbox.listLabel")}
          data-settling={settling || undefined}
          style={settling ? { pointerEvents: "none" } : undefined}
          className="group/inbox flex min-h-0 flex-col gap-4 overflow-y-auto outline-none"
        >
          {isOpen && (
            <DialogBoundary hasTitle>
              <InboxList onAnswer={answer} onGoTo={goTo} />
            </DialogBoundary>
          )}
        </div>
        <InboxNotice />
        <InboxKeys />
      </DialogContent>
    </Dialog>
  );
}
