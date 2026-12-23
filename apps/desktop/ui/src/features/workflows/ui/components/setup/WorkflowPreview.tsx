import { CircleCheck, CircleDashed, GitBranch, Layers, Ticket } from "lucide-react";
import { Fragment, useId } from "react";
import { useTranslation } from "react-i18next";
import type { ArtifactFileView_Serialize, ArtifactView_Serialize } from "@/bindings";
import { cn } from "@/shared/lib/utils";
import { Alert } from "@/shared/ui/molecules/alert";
import { firstFiles, LIST_PART } from "../../../domain/longLists";
import type { ProfilePreview } from "../../hooks/useProfilePreview";
import { useShownPart } from "../../hooks/useShownPart";
import { CutNote } from "../CutNote";
import { ShowMoreButton } from "../ShowMoreButton";

/** The kinds whose backend message is the reason itself (what is wrong with the profile). */
const SHOWS_MESSAGE = new Set(["invalidProfile", "unsupportedVersion"]);

/** Whether `file` is a task list that could not be read; in a cut listing it may just not have been. */
function isUnreadable(artifact: ArtifactView_Serialize, file: ArtifactFileView_Serialize, isCut: boolean): boolean {
  return artifact.kind === "tasks" && file.exists && file.progress === null && !isCut;
}

function ArtifactItem({ artifact, isCut }: { artifact: ArtifactView_Serialize; isCut: boolean }) {
  const { t } = useTranslation();
  const exists = artifact.files.some((file) => file.exists);
  let detail: string | null = null;
  if (artifact.missingVariable !== null) {
    detail = t("workflows.setup.preview.needs", { variable: `{${artifact.missingVariable}}` });
  } else if (artifact.files.length === 0) {
    detail = t(isCut ? "workflows.cut.nothing" : "workflows.setup.preview.noMatches");
  } else if (!exists) {
    detail = t("workflows.setup.preview.missing");
  }
  const Icon = exists ? CircleCheck : CircleDashed;
  return (
    <li data-exists={exists} className={cn("flex items-start gap-2 py-1 text-xs", !exists && "opacity-90 dark:opacity-55")}>
      <Icon aria-hidden className={cn("mt-0.5 size-3.5 shrink-0", exists ? "text-success" : "text-muted-foreground")} />
      <div className="flex min-w-0 flex-col">
        <span className="font-medium">{artifact.label}</span>
        {artifact.files.map((file) => (
          <Fragment key={file.path}>
            <span className="truncate font-mono text-[11px] text-muted-foreground" title={file.path}>
              {file.path}
            </span>
            {isUnreadable(artifact, file, isCut) && (
              <span className="text-muted-foreground italic">{t("workflows.setup.preview.unreadable")}</span>
            )}
          </Fragment>
        ))}
        {detail !== null && <span className="text-muted-foreground italic">{detail}</span>}
      </div>
    </li>
  );
}

/** The artifacts with their files; only the first part of very many files until the user asks for more. */
function ArtifactItems({ artifacts, isCut }: { artifacts: readonly ArtifactView_Serialize[]; isCut: boolean }) {
  const { t } = useTranslation();
  const { limit, showMore } = useShownPart(LIST_PART);
  const { shown, hidden } = firstFiles(artifacts, limit);
  return (
    <>
      <ul aria-label={t("workflows.setup.preview.listLabel")} className="flex flex-col">
        {shown.map((artifact, index) => (
          <ArtifactItem key={`${artifact.id}:${String(index)}`} artifact={artifact} isCut={isCut} />
        ))}
      </ul>
      <ShowMoreButton what="files" hidden={hidden} onShowMore={showMore} />
    </>
  );
}

/** What the profile being edited would show now: branch, ticket, feature and which artifacts resolve. */
export function WorkflowPreview({ state }: { state: ProfilePreview }) {
  const { t } = useTranslation();
  const titleId = useId();
  const { preview, error, status } = state;

  return (
    <section aria-labelledby={titleId} className="flex flex-col gap-2 rounded-md border border-border bg-muted/30 p-3">
      <div className="flex items-baseline justify-between gap-2">
        <h4 id={titleId} className="text-sm font-semibold">
          {t("workflows.setup.preview.title")}
        </h4>
        {status === "loading" && (
          <span className="text-xs text-muted-foreground">{t("workflows.setup.preview.loading")}</span>
        )}
      </div>
      <p className="text-xs text-muted-foreground">{t("workflows.setup.preview.hint")}</p>
      {error !== null && (
        <Alert className="px-2 py-1">
          {SHOWS_MESSAGE.has(error.kind)
            ? t("workflows.setup.preview.failed", { message: error.message })
            : t(`workflows.errors.${error.kind}`)}
        </Alert>
      )}
      {preview !== null && (
        <>
          <div className="flex flex-wrap gap-x-3 gap-y-1 text-xs">
            <span className="inline-flex items-center gap-1">
              <GitBranch aria-hidden className="size-3" />
              {preview.branch === null
                ? t("workflows.setup.preview.branchUnknown")
                : t("workflows.setup.preview.branch", { branch: preview.branch })}
            </span>
            <span className="inline-flex items-center gap-1">
              <Ticket aria-hidden className="size-3" />
              {preview.ticket === null
                ? t("workflows.setup.preview.noTicket")
                : t("workflows.setup.preview.ticket", { id: preview.ticket.id })}
            </span>
            {preview.feature !== null && (
              <span className="inline-flex items-center gap-1">
                <Layers aria-hidden className="size-3" />
                {t("workflows.setup.preview.feature", { name: preview.feature })}
              </span>
            )}
          </div>
          {preview.isCut && <CutNote>{t("workflows.cut.files")}</CutNote>}
          <ArtifactItems artifacts={preview.artifacts} isCut={preview.isCut} />
        </>
      )}
    </section>
  );
}
