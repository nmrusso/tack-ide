import { ShieldAlert, ShieldCheck } from "lucide-react";
import { useId, useRef, useState } from "react";
import { useTranslation } from "react-i18next";
import type { ProjectView } from "@/bindings";
import type { ProjectErrorKind } from "@/features/projects/domain/types";
import { useProjectsStore } from "@/features/projects/ui/stores/projectsStore";
import { Button } from "@/shared/ui/atoms/button";
import { ErrorLine } from "@/shared/ui/molecules/error-line";
import { TrustProjectDialog } from "./TrustProjectDialog";

/**
 * Project settings → Trust: whether the user trusts the project, what that allows, and the button
 * that changes it. Trusting asks first; taking the trust back does not. Both apply at once.
 */
export function TrustSettingsPage({ project }: { project: ProjectView }) {
  const { t } = useTranslation();
  const hintId = useId();
  const saving = useRef(false);
  const [asking, setAsking] = useState(false);
  const [error, setError] = useState<ProjectErrorKind | null>(null);
  const { trusted } = project;
  const Icon = trusted ? ShieldCheck : ShieldAlert;

  const change = (next: boolean) => {
    if (saving.current) return;
    saving.current = true;
    setError(null);
    void useProjectsStore
      .getState()
      .setTrust(project.id, next)
      .then((refused) => {
        saving.current = false;
        setError(refused);
      });
  };

  return (
    <div className="grid gap-4">
      <div className="flex items-start gap-3">
        <Icon aria-hidden className="mt-0.5 size-4 shrink-0 text-muted-foreground" />
        <div className="grid gap-0.5">
          <p role="status" className="text-sm font-medium">
            {trusted ? t("projects.trust.settings.trusted") : t("projects.trust.settings.untrusted")}
          </p>
          <p id={hintId} className="text-xs text-muted-foreground">
            {trusted ? t("projects.trust.settings.trustedHint") : t("projects.trust.settings.untrustedHint")}
          </p>
        </div>
      </div>
      <p className="text-xs text-muted-foreground">{t("projects.trust.settings.scope")}</p>
      <Button
        variant="outline"
        size="sm"
        className="justify-self-start"
        aria-describedby={hintId}
        onClick={() => {
          if (trusted) change(false);
          else setAsking(true);
        }}
      >
        {trusted ? t("projects.trust.settings.revoke") : t("projects.trust.settings.trust")}
      </Button>
      <ErrorLine>{error && t(`projects.errors.${error}`)}</ErrorLine>
      <TrustProjectDialog
        open={asking}
        project={project.name}
        onConfirm={() => {
          change(true);
        }}
        onClose={() => {
          setAsking(false);
        }}
      />
    </div>
  );
}
