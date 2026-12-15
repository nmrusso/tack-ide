import type { TFunction } from "i18next";
import { Loader2Icon, SparklesIcon, XIcon } from "lucide-react";
import { useCallback, useEffect, useRef, useState, type KeyboardEvent } from "react";
import { useTranslation } from "react-i18next";
import type { AssistProvider } from "@/features/assist/domain/types";
import { useAssistStore, type AssistActivity, type AssistError, type AssistSession } from "@/features/assist/ui/stores/assistStore";
import { languageForFile } from "@/shared/lib/codemirror/setup";
import { HighlightedCode } from "@/shared/ui/molecules/highlighted-code";
import { MarkdownContent } from "@/features/files";
import { useSettingsDialogStore } from "@/features/settings";
import { matchesShortcut, useShortcutTitle } from "@/shared/shortcuts";
import { Button } from "@/shared/ui/atoms/button";
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from "@/shared/ui/atoms/select";
import { AssistPrompt } from "./AssistPrompt";
import { baseName } from "@/shared/lib/paths";

const PROVIDERS = ["claude", "codex"] as const satisfies readonly AssistProvider[];
const MODES = ["edit", "ask"] as const satisfies readonly AssistSession["mode"][];

export interface AssistPanelActions {
  /** Puts an Edit result in the buffer. */
  accept: () => void;
  /** `Esc`: cancels a running request, else closes (rejects a result). */
  dismiss: () => void;
  /** Inserts code at the editor's cursor. */
  insert: (code: string) => void;
  /** Replaces the target selection with code (`null` when the target is the cursor). */
  replace: ((code: string) => void) | null;
  openFile: (path: string) => void;
}

interface AssistPanelProps {
  session: AssistSession;
  /** Settings → Assistant's provider (what runs when the request does not override it). */
  configuredProvider: AssistProvider;
  actions: AssistPanelActions;
}

function targetText(t: TFunction, session: AssistSession): string {
  const { target } = session;
  if (target.kind === "cursor") return t("assist.target.cursor", { line: target.line, column: target.column });
  if (target.startLine === target.endLine) return t("assist.target.line", { line: target.startLine });
  return t("assist.target.selection", { from: target.startLine, to: target.endLine });
}

function activityText(t: TFunction, activity: AssistActivity | null, writing: boolean): string {
  if (!activity) return writing ? t("assist.progress.writing") : t("assist.progress.thinking");
  const { tool, target } = activity;
  const kind = tool.toLowerCase();
  if (target) {
    if (kind === "read") return t("assist.progress.read", { target });
    if (kind === "grep") return t("assist.progress.grep", { target });
    if (kind === "glob") return t("assist.progress.glob", { target });
    if (kind === "shell" || kind === "bash" || kind === "exec" || kind === "command") {
      return t("assist.progress.shell", { target });
    }
    return t("assist.progress.toolOn", { tool, target });
  }
  return t("assist.progress.tool", { tool });
}

/** The agent's text without the marker lines of an Edit answer, last lines only. */
function streamTail(streamed: string, lines = 6): string {
  return streamed
    .split("\n")
    .filter((line) => !/^<<<TACK-CODE-(BEGIN|END)-/.test(line.trim()))
    .slice(-lines)
    .join("\n")
    .trim();
}

function Header({ session, provider, configuredProvider, onClose }: {
  session: AssistSession;
  provider: AssistProvider;
  configuredProvider: AssistProvider;
  onClose: () => void;
}) {
  const { t } = useTranslation();
  const closeTitle = useShortcutTitle(t("assist.panel.close"), "assist.dismiss");
  const editing = session.phase === "prompt";
  const store = useAssistStore.getState;
  const providerName = (value: AssistProvider) =>
    value === configuredProvider
      ? t("assist.providers.configured", { name: t(`providers.cliNames.${value}`) })
      : t(`providers.cliNames.${value}`);
  return (
    <div className="flex flex-wrap items-center gap-2">
      <SparklesIcon aria-hidden className="size-3.5 text-muted-foreground" />
      <span className="font-medium">{t("assist.panel.label")}</span>
      <span className="font-mono text-[11px] text-muted-foreground">{targetText(t, session)}</span>
      <div className="ml-auto flex items-center gap-1.5">
        {editing ? (
          <>
            <div role="group" aria-label={t("assist.modes.label")} className="flex rounded-md border border-border p-0.5">
              {MODES.map((mode) => (
                <Button
                  key={mode}
                  type="button"
                  size="xs"
                  variant={session.mode === mode ? "secondary" : "ghost"}
                  aria-pressed={session.mode === mode}
                  title={t(mode === "edit" ? "assist.modes.editHint" : "assist.modes.askHint")}
                  onClick={() => {
                    store().setMode(session.path, mode);
                  }}
                  className="h-5 px-2"
                >
                  {t(`assist.modes.${mode}`)}
                </Button>
              ))}
            </div>
            <Select
              value={provider}
              onValueChange={(value) => {
                const picked = PROVIDERS.find((candidate) => candidate === value);
                if (picked) store().setProvider(session.path, picked === configuredProvider ? null : picked);
              }}
            >
              <SelectTrigger size="sm" aria-label={t("assist.providers.label")} className="h-6 min-w-36 text-xs">
                <SelectValue />
              </SelectTrigger>
              <SelectContent>
                {PROVIDERS.map((value) => (
                  <SelectItem key={value} value={value}>
                    {providerName(value)}
                  </SelectItem>
                ))}
              </SelectContent>
            </Select>
          </>
        ) : (
          <span className="text-[11px] text-muted-foreground">
            {t(`assist.modes.${session.mode}`)} · {t(`providers.cliNames.${provider}`)}
          </span>
        )}
        <Button
          type="button"
          size="icon-xs"
          variant="ghost"
          aria-label={t("assist.panel.close")}
          title={closeTitle}
          onClick={onClose}
        >
          <XIcon aria-hidden />
        </Button>
      </div>
    </div>
  );
}

function FollowUpField({ path }: { path: string }) {
  const { t } = useTranslation();
  const [text, setText] = useState("");
  const onKeyDown = (event: KeyboardEvent<HTMLInputElement>) => {
    if (event.nativeEvent.isComposing || !matchesShortcut("assist.send", event.nativeEvent)) return;
    event.preventDefault();
    event.stopPropagation();
    if (text.trim()) void useAssistStore.getState().followUp(path, text);
  };
  return (
    <input
      aria-label={t("assist.result.followUp")}
      value={text}
      placeholder={t("assist.result.followUpPlaceholder")}
      spellCheck={false}
      onChange={(event) => {
        setText(event.target.value);
      }}
      onKeyDown={onKeyDown}
      className="h-6 min-w-40 flex-1 rounded-md border border-input bg-background px-2 text-xs text-foreground outline-none placeholder:text-muted-foreground focus-visible:border-ring focus-visible:ring-2 focus-visible:ring-ring/50"
    />
  );
}

function Progress({ session, provider, onCancel, onOpenFile }: {
  session: AssistSession;
  provider: AssistProvider;
  onCancel: () => void;
  onOpenFile: (path: string) => void;
}) {
  const { t } = useTranslation();
  const cancelTitle = useShortcutTitle(t("assist.progress.cancel"), "assist.dismiss");
  const tail = session.mode === "edit" ? streamTail(session.streamed) : "";
  return (
    <div className="flex flex-col gap-1.5">
      <div className="flex items-center gap-2">
        <Loader2Icon aria-hidden className="size-3.5 animate-spin text-muted-foreground" />
        <span>{t("assist.progress.working", { provider: t(`providers.cliNames.${provider}`) })}</span>
        <span role="status" className="truncate font-mono text-[11px] text-muted-foreground">
          {activityText(t, session.activity, session.streamed.length > 0)}
        </span>
        <Button
          type="button"
          size="xs"
          variant="outline"
          className="ml-auto"
          title={cancelTitle}
          onClick={onCancel}
        >
          {t("assist.progress.cancel")}
        </Button>
      </div>
      {session.mode === "ask" && session.streamed.trim() && (
        <div className="max-h-72 overflow-auto rounded-md border border-border bg-background px-3 py-2 text-xs">
          <MarkdownContent source={session.streamed} documentPath={session.path} root={session.root} onOpenFile={onOpenFile} />
        </div>
      )}
      {tail && (
        <pre aria-hidden className="max-h-24 overflow-hidden whitespace-pre-wrap font-mono text-[11px] text-muted-foreground">
          {tail}
        </pre>
      )}
    </div>
  );
}

function EditProposal({ session, replacement, actions }: {
  session: AssistSession;
  replacement: string;
  actions: AssistPanelActions;
}) {
  const { t } = useTranslation();
  const acceptTitle = useShortcutTitle(t("assist.result.accept"), "assist.accept");
  const rejectTitle = useShortcutTitle(t("assist.result.reject"), "assist.dismiss");
  const language = languageForFile(baseName(session.path))?.name ?? null;
  const atCursor = session.target.kind === "cursor";
  const label = atCursor ? t("assist.result.insertion") : t("assist.result.proposed");
  const code = replacement.replace(/\n$/, "");
  return (
    <div className="flex flex-col gap-1.5">
      <section aria-label={label} className="overflow-hidden rounded-md border border-border">
        {code ? (
          <pre className="max-h-80 overflow-auto border-l-2 border-[var(--git-added)] bg-[color-mix(in_oklch,var(--git-added)_14%,transparent)] px-3 py-1.5 font-mono text-[12.5px] leading-[1.5]">
            {language ? <HighlightedCode code={code} language={language} /> : <code>{code}</code>}
          </pre>
        ) : (
          <p className="px-3 py-1.5 text-muted-foreground">{t("assist.result.removesAll")}</p>
        )}
      </section>
      <div className="flex flex-wrap items-center gap-1.5">
        <Button type="button" size="xs" title={acceptTitle} onClick={actions.accept}>
          {t("assist.result.accept")}
        </Button>
        <Button
          type="button"
          size="xs"
          variant="outline"
          title={rejectTitle}
          onClick={actions.dismiss}
        >
          {t("assist.result.reject")}
        </Button>
        <FollowUpField path={session.path} />
      </div>
    </div>
  );
}

function AskAnswer({ session, markdown, actions }: { session: AssistSession; markdown: string; actions: AssistPanelActions }) {
  const { t } = useTranslation();
  const closeTitle = useShortcutTitle(t("assist.result.close"), "assist.dismiss");
  const { insert, replace } = actions;
  const codeBlockActions = useCallback(
    (code: string) => (
      <>
        <Button type="button" size="xs" variant="outline" onClick={() => { insert(code); }}>
          {t("assist.result.insert")}
        </Button>
        {replace && (
          <Button type="button" size="xs" variant="outline" onClick={() => { replace(code); }}>
            {t("assist.result.replace")}
          </Button>
        )}
      </>
    ),
    [insert, replace, t],
  );
  return (
    <div className="flex flex-col gap-1.5">
      <section
        aria-label={t("assist.result.answer")}
        className="max-h-96 overflow-auto rounded-md border border-border bg-background px-3 py-2 text-xs"
      >
        <MarkdownContent
          source={markdown}
          documentPath={session.path}
          root={session.root}
          onOpenFile={actions.openFile}
          codeBlockActions={codeBlockActions}
        />
      </section>
      <div className="flex flex-wrap items-center gap-1.5">
        <Button
          type="button"
          size="xs"
          variant="outline"
          title={closeTitle}
          onClick={actions.dismiss}
        >
          {t("assist.result.close")}
        </Button>
        <FollowUpField path={session.path} />
      </div>
    </div>
  );
}

/** Errors a setting can fix: they offer Settings → Assistant. */
const SETTINGS_FIXES: ReadonlySet<AssistError["kind"]> = new Set(["cliMissing", "notAuthenticated", "timeout", "rateLimited"]);

function ErrorView({ session, error, provider }: { session: AssistSession; error: AssistError; provider: AssistProvider }) {
  const { t } = useTranslation();
  const store = useAssistStore.getState;
  const name = t(`providers.cliNames.${provider}`);
  const text = t(`assist.errors.${error.kind}`, { provider: name, login: t(`assist.errors.login.${provider}`) });
  const detail = error.message.trim();
  return (
    <div className="flex flex-col gap-1.5">
      <div role="alert" className="flex flex-col gap-0.5 rounded-md border border-destructive/40 bg-destructive/10 px-3 py-2">
        <p className="text-destructive">{text}</p>
        {detail && detail !== text && <p className="whitespace-pre-wrap font-mono text-[11px] text-muted-foreground">{detail}</p>}
      </div>
      <div className="flex flex-wrap gap-1.5">
        <Button type="button" size="xs" onClick={() => void store().retry(session.path)}>
          {t("common.retry")}
        </Button>
        <Button
          type="button"
          size="xs"
          variant="outline"
          onClick={() => {
            store().editInstruction(session.path);
          }}
        >
          {t("assist.errors.editInstruction")}
        </Button>
        {SETTINGS_FIXES.has(error.kind) && (
          <Button
            type="button"
            size="xs"
            variant="ghost"
            onClick={() => {
              useSettingsDialogStore.getState().show("assistant");
            }}
          >
            {t("assist.errors.openSettings")}
          </Button>
        )}
      </div>
    </div>
  );
}

/**
 * The code assistant under its target in the editor: the prompt (Edit / Ask, provider for this
 * request, `@` mentions), the progress (what the agent reads, Cancel), then the result — an Edit as
 * the proposed code with Accept / Reject, an answer as Markdown whose code blocks go to the editor —
 * or an error that says what to do. `Esc` cancels or closes, `Ctrl+Enter` accepts (registered keys).
 */
export function AssistPanel({ session, configuredProvider, actions }: AssistPanelProps) {
  const { t } = useTranslation();
  const rootRef = useRef<HTMLDivElement>(null);
  const provider = session.provider ?? configuredProvider;
  const { phase } = session;

  // Out of the prompt (its field gone), the keyboard stays in the panel for `Esc` / `Ctrl+Enter`.
  useEffect(() => {
    const root = rootRef.current;
    if (!root || phase === "prompt") return;
    const focused = document.activeElement;
    if (!focused || focused === document.body || (root.contains(focused) && focused !== root)) root.focus();
  }, [phase]);

  const onKeyDown = (event: KeyboardEvent<HTMLDivElement>) => {
    const native = event.nativeEvent;
    if (native.isComposing || event.defaultPrevented) return;
    const accept = matchesShortcut("assist.accept", native) && session.phase === "done" && session.result?.kind === "edit";
    const dismiss = !accept && matchesShortcut("assist.dismiss", native);
    if (!accept && !dismiss) return;
    event.preventDefault();
    event.stopPropagation();
    if (accept) actions.accept();
    else actions.dismiss();
  };

  return (
    <div
      ref={rootRef}
      role="group"
      aria-label={t("assist.panel.label")}
      tabIndex={-1}
      onKeyDown={onKeyDown}
      className="flex max-w-3xl flex-col gap-2 rounded-md border border-border bg-card px-3 py-2 font-sans text-xs whitespace-normal text-card-foreground shadow-sm outline-none focus-visible:ring-2 focus-visible:ring-ring/50"
    >
      <Header session={session} provider={provider} configuredProvider={configuredProvider} onClose={actions.dismiss} />
      {phase === "prompt" && <AssistPrompt session={session} />}
      {phase === "running" && (
        <Progress
          session={session}
          provider={provider}
          onCancel={() => {
            useAssistStore.getState().cancel(session.path);
          }}
          onOpenFile={actions.openFile}
        />
      )}
      {phase === "done" && session.result?.kind === "edit" && (
        <EditProposal session={session} replacement={session.result.replacement} actions={actions} />
      )}
      {phase === "done" && session.result?.kind === "ask" && (
        <AskAnswer session={session} markdown={session.result.markdown} actions={actions} />
      )}
      {phase === "error" && session.error && <ErrorView session={session} error={session.error} provider={provider} />}
    </div>
  );
}
