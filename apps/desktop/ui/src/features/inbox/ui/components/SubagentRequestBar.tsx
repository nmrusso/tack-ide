import { Bot } from "lucide-react";
import { useEffect, useMemo } from "react";
import { useTranslation } from "react-i18next";
import { subagentLabel } from "@/features/inbox/domain/describeRequest";
import { keyOf, NO_REQUESTS, subagentRequests } from "@/features/inbox/domain/requests";
import { shownWhole } from "@/features/inbox/domain/shownWhole";
import type { PendingRequest, RequestAnswer } from "@/features/inbox/domain/types";
import { useInboxStore } from "@/features/inbox/ui/stores/inboxStore";
import { focusActiveSession } from "@/features/sessions";
import { cn } from "@/shared/lib/utils";
import { isFreshPress } from "@/shared/shortcuts";
import { Button } from "@/shared/ui/atoms/button";
import { VisibleText } from "@/shared/ui/atoms/visible-text";
import { useSettling } from "../hooks/useSettling";
import { useWholeInSight } from "../hooks/useWholeInSight";
import { PlainFields } from "./UnshownFields";

/** What the request is about: all of it when an allow is offered, else its first line. */
function Asked({ request }: { request: PendingRequest }) {
  const { t } = useTranslation();
  const whole = shownWhole(request);
  if (!whole) {
    return (
      <>
        {request.summary !== "" && (
          <code className="block truncate font-mono text-foreground">
            <VisibleText>{request.summary}</VisibleText>
          </code>
        )}
        {request.kind === "permission" && <p className="text-muted-foreground">{t("inbox.bar.more")}</p>}
      </>
    );
  }
  return (
    <>
      <code className="block font-mono break-all whitespace-pre-wrap text-foreground">
        <VisibleText>{whole.text}</VisibleText>
      </code>
      {whole.note && (
        <p className="break-words text-muted-foreground">
          <VisibleText>{whole.note}</VisibleText>
        </p>
      )}
      {request.cwd && (
        <p className="font-mono text-[0.7rem] break-all text-muted-foreground">
          <VisibleText>{t("inbox.item.cwd", { cwd: request.cwd })}</VisibleText>
        </p>
      )}
      <PlainFields request={request} />
    </>
  );
}

/**
 * One request in the bar. Mounted per request (by key), so each one starts with the pause of
 * something that just came up: a press aimed at the one before it, or at the terminal, answers nothing.
 */
function RequestBar({ request, count }: { request: PendingRequest; count: number }) {
  const { t } = useTranslation();
  const key = keyOf(request);
  const [settling, restart] = useSettling();
  const sending = useInboxStore((s) => s.sending[key] === true);
  const error = useInboxStore((s) => s.errors[key]);
  const agent = subagentLabel(t, request) ?? t("inbox.item.subagent");
  const { barRef, textRef, inSight, isInSight } = useWholeInSight();
  const isShort = shownWhole(request) !== null;
  const canAllow = isShort && inSight === true;
  const canDeny = request.kind === "permission";

  // Allow came up (the pane grew): maybe under the pointer, so with the pause of something new.
  useEffect(() => {
    if (canAllow) restart();
  }, [canAllow, restart]);

  const answer = (value: RequestAnswer) => {
    if (settling) {
      restart();
      return;
    }
    const held = barRef.current?.contains(document.activeElement) ?? false;
    void useInboxStore
      .getState()
      .answer(request.sessionId, request.id, value)
      .then((left) => {
        // The button pressed from the keyboard is gone with its request.
        if (left && held) focusActiveSession();
      });
  };

  return (
    <section
      ref={barRef}
      aria-label={t("inbox.bar.label", { agent })}
      data-settling={settling || undefined}
      onMouseDown={(event) => {
        // A press on the bar leaves the keyboard where it is: in the terminal.
        event.preventDefault();
      }}
      onPointerDown={() => {
        if (settling) restart();
      }}
      onKeyDown={(event) => {
        // A key still down presses nothing, as in the inbox.
        if ((event.key === "Enter" || event.key === " ") && !isFreshPress(event.nativeEvent)) event.preventDefault();
      }}
      // Over the terminal's own scrollbar too (z-index 11), which would lie on the text.
      className="@container absolute inset-x-0 top-0 z-20 flex max-h-full flex-col overflow-hidden border-b border-warning/50 bg-card text-xs text-card-foreground shadow-md"
    >
      {/* In a pane too small for both, the text gives way (it scrolls) and the buttons stay in sight. */}
      <div className="flex min-h-0 flex-col gap-x-3 gap-y-1.5 bg-warning/10 px-2 py-1.5 @sm:flex-row">
        <div ref={textRef} className="min-h-0 min-w-0 flex-1 overflow-y-auto">
          <div role="status" className="flex gap-x-2">
            <Bot aria-hidden className="mt-0.5 size-3.5 shrink-0 text-warning" />
            <div className="flex min-w-0 flex-1 flex-col gap-0.5">
              <p className="flex gap-1.5">
                <strong className={cn("min-w-0 font-semibold break-words", !isShort && "line-clamp-2")}>
                  {t(`inbox.bar.asks.${request.kind}`, { agent })}
                </strong>
                {count > 1 && <span className="shrink-0 text-muted-foreground">{t("inbox.bar.position", { count })}</span>}
              </p>
              <Asked request={request} />
            </div>
          </div>
        </div>
        <div className="flex shrink-0 flex-row-reverse items-center justify-between gap-x-2 gap-y-1 @sm:flex-col @sm:items-end @sm:justify-start">
          <div className={cn("flex shrink-0 items-center gap-1.5", settling && "pointer-events-none opacity-40")}>
            <Button
              type="button"
              variant="outline"
              size="xs"
              onClick={() => {
                if (settling) restart();
                else useInboxStore.getState().open({ sessionId: request.sessionId, requestId: request.id });
              }}
            >
              {t("inbox.actions.review")}
            </Button>
            {canDeny && (
              <Button
                type="button"
                variant="outline"
                size="xs"
                disabled={sending}
                onClick={() => {
                  answer({ kind: "deny", message: (useInboxStore.getState().denyMessages[key] ?? "").trim() });
                }}
              >
                {t("inbox.actions.deny")}
              </Button>
            )}
            {isShort && (
              <Button
                type="button"
                size="xs"
                disabled={sending || !canAllow}
                // It keeps its room, so whether the text fits never depends on whether it is offered.
                style={canAllow ? undefined : { visibility: "hidden", order: -1 }}
                onClick={() => {
                  if (isInSight()) answer({ kind: "allow" });
                }}
              >
                {t("inbox.actions.allow")}
              </Button>
            )}
          </div>
          {isShort && inSight === false && (
            // No taller than the buttons beside it, no wider than those above it: it takes no room from the text.
            <p className="line-clamp-2 min-w-0 leading-3 text-muted-foreground @sm:w-0 @sm:min-w-full @sm:text-right">
              {t("inbox.bar.cut")}
            </p>
          )}
        </div>
      </div>
      {error && (
        <p role="alert" className="min-h-0 overflow-y-auto bg-warning/10 px-2 pb-1.5 text-destructive">
          {t(`inbox.errors.${error.kind}`)}
        </p>
      )}
    </section>
  );
}

/**
 * Over a session's terminal while one of its subagents waits for an answer (TECHNICAL.md §3.5 Inbox):
 * the oldest request, with how many there are. The terminal shows nothing of a background subagent's
 * meanwhile (a foreground one's prompt is there too). It lies over the terminal's first lines and takes
 * no room, so the terminal never changes size with it. Render it only while the session is on screen:
 * each time it comes up, its pause starts.
 *
 * The inbox's rules hold: Allow only next to the whole request, which must be short (`shownWhole`) and
 * measured to be all in sight (`useWholeInSight`); one press answers one request, and nothing here takes
 * the keyboard. Questions and plans are only reviewed.
 */
export function SubagentRequestBar({ sessionId }: { sessionId: string }) {
  const requests = useInboxStore((s) => s.bySession[sessionId] ?? NO_REQUESTS);
  const asked = useMemo(() => subagentRequests(requests), [requests]);
  const oldest = asked[0];
  return oldest ? <RequestBar key={keyOf(oldest)} request={oldest} count={asked.length} /> : null;
}
