import { Plus } from "lucide-react";
import { useId, type ReactNode } from "react";
import { useTranslation } from "react-i18next";
import type { FeatureSourceView } from "@/bindings";
import { pickOption } from "@/shared/lib/list";
import { Button } from "@/shared/ui/atoms/button";
import { Input } from "@/shared/ui/atoms/input";
import { Label } from "@/shared/ui/atoms/label";
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from "@/shared/ui/atoms/select";
import { ArtifactRowFields } from "./ArtifactRowFields";
import { blankRow, moveRow, type ProfileForm } from "../../../domain/profileForm";

const SOURCES: readonly FeatureSourceView[] = ["branch", "latest"];

interface ProfileFormFieldsProps {
  form: ProfileForm;
  /** Read-only (a preset, or the repository's file). */
  disabled: boolean;
  onChange: (form: ProfileForm) => void;
}

function Field({ label, hint, children, id }: { label: string; hint?: string; children: ReactNode; id: string }) {
  return (
    <div className="grid gap-1.5">
      <Label htmlFor={id}>{label}</Label>
      {children}
      {hint !== undefined && <span className="text-xs text-muted-foreground">{hint}</span>}
    </div>
  );
}

/** The fields of a workflow profile: name, artifacts, ticket rule and feature folders. */
export function ProfileFormFields({ form, disabled, onChange }: ProfileFormFieldsProps) {
  const { t } = useTranslation();
  const nameId = useId();
  const regexId = useId();
  const urlId = useId();
  const dirId = useId();
  const fromId = useId();
  const set = (patch: Partial<ProfileForm>) => {
    onChange({ ...form, ...patch });
  };

  return (
    <fieldset className="grid gap-5" disabled={disabled}>
      <Field id={nameId} label={t("workflows.setup.form.name")}>
        <Input
          id={nameId}
          value={form.name}
          disabled={disabled}
          className="max-w-xs"
          onChange={(event) => {
            set({ name: event.target.value });
          }}
        />
      </Field>

      <div className="grid gap-2">
        <h4 className="text-sm font-medium">{t("workflows.setup.form.artifacts")}</h4>
        <p className="text-xs text-muted-foreground">{t("workflows.setup.form.artifactsHint")}</p>
        <ol className="flex flex-col gap-2">
          {form.rows.map((row, index) => (
            <ArtifactRowFields
              key={row.key}
              n={index + 1}
              artifact={row.artifact}
              disabled={disabled}
              isFirst={index === 0}
              isLast={index === form.rows.length - 1}
              onChange={(artifact) => {
                set({ rows: form.rows.map((r) => (r.key === row.key ? { ...r, artifact } : r)) });
              }}
              onMove={(delta) => {
                set({ rows: moveRow(form.rows, index, delta) });
              }}
              onRemove={() => {
                set({ rows: form.rows.filter((r) => r.key !== row.key) });
              }}
            />
          ))}
        </ol>
        {!disabled && (
          <Button
            type="button"
            variant="outline"
            size="sm"
            className="self-start"
            onClick={() => {
              set({ rows: [...form.rows, blankRow()] });
            }}
          >
            <Plus aria-hidden />
            {t("workflows.setup.form.add")}
          </Button>
        )}
      </div>

      <div className="grid gap-3 sm:grid-cols-2">
        <h4 className="text-sm font-medium sm:col-span-2">{t("workflows.setup.form.ticket")}</h4>
        <Field id={regexId} label={t("workflows.setup.form.ticketRegex")} hint={t("workflows.setup.form.ticketRegexHint")}>
          <Input
            id={regexId}
            value={form.ticketRegex}
            disabled={disabled}
            spellCheck={false}
            className="font-mono text-xs"
            onChange={(event) => {
              set({ ticketRegex: event.target.value });
            }}
          />
        </Field>
        <Field id={urlId} label={t("workflows.setup.form.ticketUrl")} hint={t("workflows.setup.form.ticketUrlHint")}>
          <Input
            id={urlId}
            value={form.ticketUrl}
            disabled={disabled}
            spellCheck={false}
            className="font-mono text-xs"
            onChange={(event) => {
              set({ ticketUrl: event.target.value });
            }}
          />
        </Field>
      </div>

      <div className="grid gap-3 sm:grid-cols-2">
        <h4 className="text-sm font-medium sm:col-span-2">{t("workflows.setup.form.feature")}</h4>
        <Field id={dirId} label={t("workflows.setup.form.featureDir")} hint={t("workflows.setup.form.featureDirHint")}>
          <Input
            id={dirId}
            value={form.featureDir}
            disabled={disabled}
            spellCheck={false}
            className="font-mono text-xs"
            onChange={(event) => {
              set({ featureDir: event.target.value });
            }}
          />
        </Field>
        <Field id={fromId} label={t("workflows.setup.form.featureFrom")}>
          <Select
            value={form.featureFrom}
            disabled={disabled}
            onValueChange={(value) => {
              const featureFrom = pickOption(SOURCES, value);
              if (featureFrom !== null) set({ featureFrom });
            }}
          >
            <SelectTrigger id={fromId} aria-label={t("workflows.setup.form.featureFrom")}>
              <SelectValue />
            </SelectTrigger>
            <SelectContent>
              {SOURCES.map((source) => (
                <SelectItem key={source} value={source}>
                  {t(`workflows.setup.form.from.${source}`)}
                </SelectItem>
              ))}
            </SelectContent>
          </Select>
        </Field>
      </div>
    </fieldset>
  );
}
