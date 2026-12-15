import { Bot, MessageCircleQuestion, NotebookPen, ShieldQuestion, SquareTerminal } from "lucide-react";
import { useEffect, useRef } from "react";
import { useTranslation } from "react-i18next";
import type { PendingRequest, RequestAnswer } from "@/features/inbox/domain/types";
import { keyOf } from "@/features/inbox/domain/requests";
import { useInboxStore } from "@/features/inbox/ui/stores/inboxStore";
import { useNow } from "@/shared/hooks/useNow";
import { formatDateTime, formatRelativeTime } from "@/shared/lib/relativeTime";
import { toVisible } from "@/shared/lib/invisibleCharacters";
import { cn } from "@/shared/lib/utils";
import { KeyHint } from "@/shared/shortcuts";
import { Button } from "@/shared/ui/atoms/button";
import { Input } from "@/shared/ui/atoms/input";
import { VisibleText } from "@/shared/ui/atoms/visible-text";
import { requestLabel, subagentLabel } from "../../domain/describeRequest";
import { AlwaysAllow } from "./AlwaysAllow";
import { PlanReview } from "./PlanReview";
import { QuestionForm } from "./QuestionForm";
import { RequestDetail } from "./RequestDetail";
import { useDrawnRequest } from "../hooks/drawnRequests";

const KIND_ICON = {
  permission: ShieldQuestion,
  question: MessageCircleQuestion,
  plan: NotebookPen,
  openSession: SquareTerminal,
} as const;

interface InboxItemProps {
  request: PendingRequest;
  /** The session's name, as the sidebar shows it. */
  sessionName: string;
  isCurrent: boolean;
  /** Sends an answer; the inbox keeps the keyboard afterwards. */
  onAnswer: (request: PendingRequest, answer: RequestAnswer) => void;
  /** Goes to the request's session (and subagent): the inbox closes, its terminal takes the keyboard. */
  onGoTo: (request: PendingRequest) => void;
}

/** The deny field and button of a permission or question (`D` sends it too). */
function DenyForm({ request, disabled, onAnswer }: Pick<InboxItemProps, "request" | "onAnswer"> & { disabled: boolean }) {
  const { t } = useTranslation();
  const key = keyOf(request);
  const message = useInboxStore((s) => s.denyMessages[key] ?? "");
  return (
    <form
      className="flex items-center gap-2"
      onSubmit={(event) => {
        event.preventDefault();
        if (!disabled) onAnswer(request, { kind: "deny", message: message.trim() });
      }}
    >
      <Input
        aria-label={t("inbox.actions.denyLabel")}
        placeholder={t("inbox.actions.denyPlaceholder")}
        value={message}
        onChange={(event) => {
          useInboxStore.getState().setDenyMessage(key, event.target.value);
        }}
        className="h-7 flex-1 text-xs md:text-xs"
      />
      <Button type="submit" variant="outline" size="xs" disabled={disabled}>
        {t("inbox.actions.deny")}
        <KeyHint aria-hidden shortcut="inbox.deny" />
      </Button>
    </form>
  );
}

/** What can be answered from here, by kind (TECHNICAL.md §3.5 Inbox, "Answers"). */
function Answers({
  request,
  disabled,
  onAnswer,
  onGoTo,
}: Pick<InboxItemProps, "request" | "onAnswer" | "onGoTo"> & { disabled: boolean }) {
  const { t } = useTranslation();
  const { detail } = request;
  if (request.kind === "openSession") {
    return (
      <div className="flex flex-col items-start gap-1">
        {request.toolName !== null && <p className="text-xs text-muted-foreground">{t("inbox.item.onlyTerminal")}</p>}
        <Button
          type="button"
          size="xs"
          onClick={() => {
            onGoTo(request);
          }}
        >
          {t("inbox.actions.openSession")}
          <KeyHint aria-hidden shortcut="inbox.openSession" />
        </Button>
      </div>
    );
  }
  if (request.kind === "plan" && detail.kind === "plan") {
    return (
      <PlanReview
        request={request}
        plan={detail.plan}
        planFilePath={detail.planFilePath}
        disabled={disabled}
        onSendBack={(feedback) => {
          onAnswer(request, { kind: "deny", message: feedback });
        }}
        onGoTo={onGoTo}
      />
    );
  }
  if (request.kind === "question") {
    return (
      <div className="flex flex-col gap-2">
        {detail.kind === "questions" && (
          <QuestionForm
            requestKey={keyOf(request)}
            questions={detail.questions}
            disabled={disabled}
            onSubmit={(answers) => {
              onAnswer(request, { kind: "answers", answers });
            }}
          />
        )}
        <DenyForm request={request} disabled={disabled} onAnswer={onAnswer} />
      </div>
    );
  }
  return (
    <div className="flex flex-col gap-2">
      <div className="flex flex-wrap items-center gap-2">
        <Button
          type="button"
          size="xs"
          disabled={disabled}
          onClick={() => {
            onAnswer(request, { kind: "allow" });
          }}
        >
          {t("inbox.actions.allow")}
          <KeyHint aria-hidden shortcut="inbox.allow" className="[&_kbd]:bg-primary-foreground/20 [&_kbd]:text-primary-foreground" />
        </Button>
      </div>
      {request.suggestions.map((suggestion, index) => (
        <AlwaysAllow
          key={index}
          suggestion={suggestion}
          disabled={disabled}
          onAllow={() => {
            onAnswer(request, { kind: "allowAlways", suggestion: index });
          }}
        />
      ))}
      <DenyForm request={request} disabled={disabled} onAnswer={onAnswer} />
    </div>
  );
}

/**
 * One request in the inbox: a header that goes to its session (and subagent) — kind, tool, who
 * asks, where, since when — then what it is about and its answers. The current one (the one the
 * keys act on) is outlined and kept in view; its outline is dashed while it came up by itself and the
 * user has not chosen it. The answers are dimmed while the list's pause lasts.
 */
export function InboxItem({ request, sessionName, isCurrent, onAnswer, onGoTo }: InboxItemProps) {
  const { t, i18n } = useTranslation();
  const ref = useRef<HTMLLIElement>(null);
  const key = keyOf(request);
  const sending = useInboxStore((s) => s.sending[key] === true);
  const error = useInboxStore((s) => s.errors[key]);
  const isChosen = useInboxStore((s) => isCurrent && s.currentOrigin !== "byItself");
  const now = useNow(30_000);
  const language = i18n.resolvedLanguage ?? i18n.language;
  const agent = subagentLabel(t, request);
  const Icon = KIND_ICON[request.kind];

  useDrawnRequest(key, ref);

  useEffect(() => {
    if (isCurrent) ref.current?.scrollIntoView({ block: "nearest" });
  }, [isCurrent]);

  const goLabel = agent
    ? t("inbox.item.goToSubagent", { agent, session: sessionName })
    : t("inbox.item.goToSession", { session: sessionName });

  return (
    <li
      ref={ref}
      tabIndex={-1}
      data-request-id={request.id}
      aria-label={requestLabel(t, request)}
      aria-current={isCurrent ? "true" : undefined}
      onFocusCapture={() => {
        if (!isChosen) useInboxStore.getState().setCurrent(key);
      }}
      onPointerDown={() => {
        if (!isChosen) useInboxStore.getState().setCurrent(key);
      }}
      className={cn(
        "flex flex-col gap-2 rounded-md border border-border px-3 py-2 outline-none",
        isCurrent && "border-primary/60",
        isCurrent && (isChosen ? "bg-accent/30 ring-1 ring-primary/40" : "border-dashed"),
      )}
    >
      <button
        type="button"
        aria-label={goLabel}
        title={goLabel}
        onClick={() => {
          onGoTo(request);
        }}
        className="flex min-w-0 items-center gap-2 text-left text-xs hover:underline"
      >
        <Icon aria-hidden className="size-3.5 shrink-0 text-warning" />
        <span className="shrink-0 font-semibold text-foreground"><VisibleText>{request.toolName ?? t(`inbox.item.kinds.${request.kind}`)}</VisibleText></span>
        {agent && (
          <span className="inline-flex min-w-0 items-center gap-1 rounded bg-muted px-1 text-muted-foreground">
            <Bot aria-hidden className="size-3 shrink-0" />
            <span className="truncate">{agent}</span>
          </span>
        )}
        <span className="min-w-0 flex-1 truncate text-muted-foreground"><VisibleText>{request.toolName !== null ? request.summary : ""}</VisibleText></span>
        {request.receivedAt !== null && (
          <time
            dateTime={new Date(request.receivedAt).toISOString()}
            title={formatDateTime(request.receivedAt, language)}
            className="shrink-0 text-muted-foreground"
          >
            {formatRelativeTime(request.receivedAt, now, language)}
          </time>
        )}
      </button>
      {request.cwd && (
        <p className="truncate font-mono text-[0.7rem] text-muted-foreground" title={toVisible(request.cwd)}>
          <VisibleText>{t("inbox.item.cwd", { cwd: request.cwd })}</VisibleText>
        </p>
      )}
      <RequestDetail request={request} />
      <div className="group-data-settling/inbox:opacity-40">
        <Answers request={request} disabled={sending} onAnswer={onAnswer} onGoTo={onGoTo} />
      </div>
      {sending && <p className="text-xs text-muted-foreground">{t("inbox.item.sending")}</p>}
      {error && (
        <p role="alert" className="text-xs text-destructive">
          {t(`inbox.errors.${error.kind}`)}
        </p>
      )}
    </li>
  );
}
