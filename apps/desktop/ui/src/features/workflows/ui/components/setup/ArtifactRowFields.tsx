import { ArrowDown, ArrowUp, X } from "lucide-react";
import { useId } from "react";
import { useTranslation } from "react-i18next";
import type { ArtifactDraft_Serialize, ArtifactKindView, TaskMarkersDraft_Serialize } from "@/bindings";
import { pickOption } from "@/shared/lib/list";
import { Button } from "@/shared/ui/atoms/button";
import { Checkbox } from "@/shared/ui/atoms/checkbox";
import { Input } from "@/shared/ui/atoms/input";
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from "@/shared/ui/atoms/select";
import { DEFAULT_MARKERS } from "../../../domain/profileForm";

const KINDS: readonly ArtifactKindView[] = ["doc", "tasks"];
const MARKERS = ["pending", "inProgress", "done", "blocked"] as const;

interface ArtifactRowFieldsProps {
  /** 1-based position, for the fields' names. */
  n: number;
  artifact: ArtifactDraft_Serialize;
  disabled: boolean;
  isFirst: boolean;
  isLast: boolean;
  onChange: (artifact: ArtifactDraft_Serialize) => void;
  onMove: (delta: -1 | 1) => void;
  onRemove: () => void;
}

/** One artifact of the form: label, path pattern, glob, kind and, for task lists, the markers. */
export function ArtifactRowFields({ n, artifact, disabled, isFirst, isLast, onChange, onMove, onRemove }: ArtifactRowFieldsProps) {
  const { t } = useTranslation();
  const globId = useId();
  const name = artifact.label.trim() || t("workflows.setup.form.unnamed", { n });
  const markers = artifact.markers ?? DEFAULT_MARKERS;
  const setMarkers = (patch: Partial<TaskMarkersDraft_Serialize>) => {
    onChange({ ...artifact, markers: { ...markers, ...patch } });
  };

  return (
    <li className="flex flex-col gap-2 rounded-md border border-border bg-card/40 p-2">
      <div className="flex flex-wrap items-center gap-2">
        <Input
          aria-label={t("workflows.setup.form.labelOf", { n })}
          placeholder={t("workflows.setup.form.labelPlaceholder")}
          value={artifact.label}
          disabled={disabled}
          className="h-8 w-32"
          onChange={(event) => {
            onChange({ ...artifact, label: event.target.value });
          }}
        />
        <Input
          aria-label={t("workflows.setup.form.patternOf", { n })}
          placeholder={t("workflows.setup.form.patternPlaceholder")}
          value={artifact.pattern}
          disabled={disabled}
          spellCheck={false}
          className="h-8 min-w-48 flex-1 font-mono text-xs"
          onChange={(event) => {
            onChange({ ...artifact, pattern: event.target.value });
          }}
        />
        <Select
          value={artifact.kind}
          disabled={disabled}
          onValueChange={(value) => {
            const kind = pickOption(KINDS, value);
            if (kind === null) return;
            onChange({ ...artifact, kind, markers: kind === "tasks" ? (artifact.markers ?? DEFAULT_MARKERS) : null });
          }}
        >
          <SelectTrigger size="sm" className="w-32" aria-label={t("workflows.setup.form.kindOf", { n })}>
            <SelectValue />
          </SelectTrigger>
          <SelectContent>
            {KINDS.map((kind) => (
              <SelectItem key={kind} value={kind}>
                {t(`workflows.setup.form.kinds.${kind}`)}
              </SelectItem>
            ))}
          </SelectContent>
        </Select>
        <div className="flex items-center gap-1.5">
          <Checkbox
            id={globId}
            checked={artifact.isGlob}
            disabled={disabled}
            aria-label={t("workflows.setup.form.globOf", { n })}
            onCheckedChange={(checked) => {
              onChange({ ...artifact, isGlob: checked === true });
            }}
          />
          <label htmlFor={globId} aria-hidden className="text-xs text-muted-foreground">
            {t("workflows.setup.form.glob")}
          </label>
        </div>
        {!disabled && (
          <div className="ml-auto flex items-center">
            <Button
              type="button"
              variant="ghost"
              size="icon-xs"
              disabled={isFirst}
              aria-label={t("workflows.setup.form.moveUp", { label: name })}
              title={t("workflows.setup.form.moveUp", { label: name })}
              onClick={() => {
                onMove(-1);
              }}
            >
              <ArrowUp aria-hidden />
            </Button>
            <Button
              type="button"
              variant="ghost"
              size="icon-xs"
              disabled={isLast}
              aria-label={t("workflows.setup.form.moveDown", { label: name })}
              title={t("workflows.setup.form.moveDown", { label: name })}
              onClick={() => {
                onMove(1);
              }}
            >
              <ArrowDown aria-hidden />
            </Button>
            <Button
              type="button"
              variant="ghost"
              size="icon-xs"
              aria-label={t("workflows.setup.form.remove", { label: name })}
              title={t("workflows.setup.form.remove", { label: name })}
              onClick={onRemove}
            >
              <X aria-hidden />
            </Button>
          </div>
        )}
      </div>
      {artifact.kind === "tasks" && (
        <div className="flex flex-wrap items-center gap-2 pl-1 text-xs text-muted-foreground">
          <span>{t("workflows.setup.form.markers")}</span>
          {MARKERS.map((marker) => (
            <label key={marker} className="flex items-center gap-1">
              <span aria-hidden>{t(`workflows.setup.form.markerNames.${marker}`)}</span>
              <Input
                aria-label={t(`workflows.setup.form.${marker}Of`, { n })}
                value={markers[marker]}
                disabled={disabled}
                spellCheck={false}
                className="h-7 w-14 px-1.5 text-center font-mono text-xs"
                onChange={(event) => {
                  setMarkers({ [marker]: event.target.value });
                }}
              />
            </label>
          ))}
          <label className="flex items-center gap-1">
            <span aria-hidden>{t("workflows.setup.form.markerNames.section")}</span>
            <Input
              aria-label={t("workflows.setup.form.sectionOf", { n })}
              value={markers.section ?? ""}
              disabled={disabled}
              className="h-7 w-36 px-1.5 text-xs"
              onChange={(event) => {
                setMarkers({ section: event.target.value === "" ? null : event.target.value });
              }}
            />
          </label>
        </div>
      )}
    </li>
  );
}
