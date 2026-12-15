import { ShieldOff } from "lucide-react";
import { useTranslation } from "react-i18next";
import type { PendingRequest, RequestDetail as Detail } from "@/features/inbox/domain/types";
import { openExternal } from "@/shared/adapters/opener";
import { toVisible } from "@/shared/lib/invisibleCharacters";
import { cn } from "@/shared/lib/utils";
import { Badge } from "@/shared/ui/atoms/badge";
import { VisibleText } from "@/shared/ui/atoms/visible-text";
import { ExternalLink } from "@/shared/ui/molecules/external-link";
import { InlineDiff } from "@/shared/ui/molecules/inline-diff";
import { Notice } from "@/shared/ui/molecules/notice";
import { lineDiff } from "../../domain/lineDiff";
import { BLOCK } from "./detailBlock";
import { FilePath } from "./FilePath";
import { InputView } from "./InputView";
import { NotebookEditView } from "./NotebookEditView";
import { SourcePreview } from "./SourcePreview";
import { UnshownFields } from "./UnshownFields";

/** Shown before a command (not part of it). */
const PROMPT = "$ ";

function CommandView({ detail }: { detail: Extract<Detail, { kind: "command" }> }) {
  const { t } = useTranslation();
  return (
    <div className="flex flex-col gap-1">
      {detail.description && (
        <p className="text-xs text-muted-foreground">
          <VisibleText>{detail.description}</VisibleText>
        </p>
      )}
      {detail.sandboxDisabled && (
        <Notice role="note" tone="warning" icon={ShieldOff} title={t("inbox.detail.sandboxTitle")}>
          <p>{t("inbox.detail.sandboxBody")}</p>
        </Notice>
      )}
      {detail.runInBackground && (
        <Badge variant="outline" className="self-start">
          {t("inbox.detail.background")}
        </Badge>
      )}
      <pre className={cn(BLOCK, "whitespace-pre-wrap break-all")}>
        <span aria-hidden className="text-muted-foreground select-none">
          {PROMPT}
        </span>
        <VisibleText>{detail.command}</VisibleText>
      </pre>
    </div>
  );
}

function EditView({ detail }: { detail: Extract<Detail, { kind: "fileEdit" }> }) {
  const { t } = useTranslation();
  const lines = lineDiff(detail.oldString, detail.newString);
  return (
    <div className="flex flex-col gap-1">
      <div className="flex min-w-0 items-center gap-2">
        <FilePath path={detail.filePath} />
        {detail.replaceAll && (
          <span className="shrink-0 rounded bg-muted px-1 text-[0.65rem] text-muted-foreground">{t("inbox.detail.replaceAll")}</span>
        )}
      </div>
      <InlineDiff
        role="figure"
        aria-label={t("inbox.detail.diffLabel", { file: toVisible(detail.filePath) })}
        lines={lines}
        labels={{ added: t("common.diff.added"), removed: t("common.diff.removed") }}
        signs
        className={cn(BLOCK, "p-0 py-1")}
      />
    </div>
  );
}

function WriteView({ detail }: { detail: Extract<Detail, { kind: "fileWrite" }> }) {
  const { t } = useTranslation();
  return (
    <div className="flex flex-col gap-1">
      <FilePath path={detail.filePath} />
      <SourcePreview label={t("inbox.detail.writeLabel", { file: toVisible(detail.filePath) })} content={detail.content} />
    </div>
  );
}

function WebFetchView({ url, prompt }: { url: string; prompt: string | null }) {
  const { t } = useTranslation();
  return (
    <div className="flex flex-col gap-1 text-xs">
      <ExternalLink href={url} onOpen={openExternal} label={toVisible(url)} className="break-all font-mono text-sky-400 underline-offset-2">
        <VisibleText>{url}</VisibleText>
      </ExternalLink>
      {prompt && (
        <p className="text-muted-foreground">
          <VisibleText>{t("inbox.detail.fetchPrompt", { prompt })}</VisibleText>
        </p>
      )}
    </div>
  );
}

/**
 * What a request is about, typed by tool: a command, an Edit as a diff, a new file's preview, a
 * file, a URL, a web search, or the raw input of any other tool. Questions and plans render with
 * their answers (`QuestionForm`, `PlanReview`).
 */
function TypedDetail({ request }: { request: PendingRequest }) {
  const { t } = useTranslation();
  const { detail } = request;
  switch (detail.kind) {
    case "command":
      return <CommandView detail={detail} />;
    case "fileEdit":
      return <EditView detail={detail} />;
    case "fileWrite":
      return <WriteView detail={detail} />;
    case "notebookEdit":
      return <NotebookEditView detail={detail} />;
    case "file":
      return <FilePath path={detail.filePath} />;
    case "webFetch":
      return <WebFetchView url={detail.url} prompt={detail.prompt} />;
    case "webSearch":
      return (
        <p className="flex flex-col gap-0.5 text-xs">
          <span className="text-muted-foreground">{t("inbox.detail.search")}</span>
          <span className="font-mono">
            <VisibleText>{detail.query}</VisibleText>
          </span>
        </p>
      );
    case "other":
      return <InputView json={request.toolInputJson} />;
    case "none":
      return <p className="text-xs text-muted-foreground">{t("inbox.detail.waiting")}</p>;
    case "questions":
    case "plan":
      return null;
  }
}

/** What a request is about, and what of its input that does not show (`UnshownFields`). */
export function RequestDetail({ request }: { request: PendingRequest }) {
  return (
    <>
      <TypedDetail request={request} />
      <UnshownFields request={request} />
    </>
  );
}
