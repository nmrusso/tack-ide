import { useState } from "react";
import { useTranslation } from "react-i18next";
import type { FolderTrust, ProjectErrorKind } from "@/features/projects/domain/types";
import { useProjectsStore } from "@/features/projects/ui/stores/projectsStore";
import { baseName } from "@/shared/lib/paths";
import { Button } from "@/shared/ui/atoms/button";
import { ErrorLine } from "@/shared/ui/molecules/error-line";
import { TrustProjectDialog } from "./TrustProjectDialog";

interface TrustOfferProps {
  /** The folder something did not run in. */
  path: string;
  /** What `useFolderTrust(path)` says of it. */
  folder: FolderTrust | null | undefined;
  /** After confirming, the keyboard goes here; without it, back to the button. */
  onConfirmed?: (() => void) | undefined;
}

/**
 * What a notice about an untrusted folder offers: the button that trusts its project (which asks
 * first), or how to make it a project when it is in none. Renders nothing for a trusted folder, or
 * while nobody can say.
 */
export function TrustOffer({ path, folder, onConfirmed }: TrustOfferProps) {
  const { t } = useTranslation();
  const projectId = folder?.projectId ?? null;
  const name = useProjectsStore((s) => s.projects.find((p) => p.id === projectId)?.name) ?? baseName(path);
  const [asking, setAsking] = useState(false);
  const [error, setError] = useState<ProjectErrorKind | null>(null);

  if (!folder || folder.trusted) return null;
  if (projectId === null) return <span className="text-muted-foreground">{t("projects.trust.offer.noProject")}</span>;

  return (
    <>
      <Button
        variant="outline"
        size="xs"
        className="self-start"
        onClick={() => {
          setAsking(true);
        }}
      >
        {t("projects.trust.offer.action")}
      </Button>
      <ErrorLine className="text-xs">{error && t(`projects.errors.${error}`)}</ErrorLine>
      <TrustProjectDialog
        open={asking}
        project={name}
        onConfirm={() => {
          setError(null);
          void useProjectsStore.getState().setTrust(projectId, true).then(setError);
        }}
        onClose={() => {
          setAsking(false);
        }}
        onConfirmed={onConfirmed}
      />
    </>
  );
}
