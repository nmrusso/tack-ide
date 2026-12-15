import { useLayoutEffect, useRef, useState, type ReactNode } from "react";
import { useTranslation } from "react-i18next";
import type { ProviderKindView } from "@/bindings";
import { toVisible } from "@/shared/lib/invisibleCharacters";
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from "@/shared/ui/atoms/select";
import { useProviderModels } from "../hooks/useProviderModels";

const DEFAULT = "default";
const OTHER = "other";
/** A model's option value: prefixed, so no model's name is ever taken for the two above. */
const MODEL = "model:";

/** What the field of "Other…" takes from the list (which gives it the keyboard when chosen). */
export interface OtherModelField {
  /** The text field's accessible name. */
  label: string;
  placeholder: string;
  /** The typed model is saved: the list shows it as the chosen one (and takes the keyboard, if the field had it:
   * a key that closes it must not act again there, so prevent its default). */
  close: () => void;
}

export interface ModelSelectProps {
  id: string;
  describedBy?: string | undefined;
  provider: ProviderKindView;
  /** The model chosen, in the list or not; `null` for the CLI's default. */
  value: string | null;
  onChange: (model: string | null) => void;
  /** The text field where a model that is not in the list is typed. */
  renderOther: (field: OtherModelField) => ReactNode;
  size?: "sm" | "default";
  className?: string;
}

/**
 * The model a CLI runs, from a list: Default (nothing is passed), the provider's models, the
 * current one when it is not among them, and "Other…", which opens a text field to type one.
 */
export function ModelSelect({
  id,
  describedBy,
  provider,
  value,
  onChange,
  renderOther,
  size = "default",
  className,
}: ModelSelectProps) {
  const { t } = useTranslation();
  const models = useProviderModels(provider);
  const [typing, setTyping] = useState(false);
  const triggerRef = useRef<HTMLButtonElement>(null);
  /** Around the text field. */
  const otherRef = useRef<HTMLDivElement>(null);
  /** "Other…" was just chosen: the text field takes the keyboard once the list is closed. */
  const focusInput = useRef(false);
  /** The text field closed with the keyboard in it: the list takes it (once the field is gone, so it saves nothing twice). */
  const wasTyping = useRef(false);
  useLayoutEffect(() => {
    if (wasTyping.current && !typing && document.activeElement === document.body) triggerRef.current?.focus();
    wasTyping.current = typing;
  }, [typing]);

  const unlisted = value !== null && !models.some((model) => model.id === value) ? value : null;
  const choose = (option: string) => {
    if (option === OTHER) {
      focusInput.current = true;
      setTyping(true);
      return;
    }
    setTyping(false);
    onChange(option.startsWith(MODEL) ? option.slice(MODEL.length) : null);
  };
  const close = () => {
    setTyping(false);
  };

  return (
    <div className="grid gap-1.5">
      <Select value={typing ? OTHER : value === null ? DEFAULT : MODEL + value} onValueChange={choose}>
        <SelectTrigger ref={triggerRef} id={id} size={size} aria-describedby={describedBy} className={className}>
          <SelectValue />
        </SelectTrigger>
        <SelectContent
          onCloseAutoFocus={(event) => {
            if (!focusInput.current) return;
            focusInput.current = false;
            event.preventDefault();
            const field = otherRef.current?.querySelector("input");
            field?.focus();
            field?.select();
          }}
        >
          <SelectItem value={DEFAULT}>{t("providers.models.default")}</SelectItem>
          {models.map((model) => (
            <SelectItem key={model.id} value={MODEL + model.id}>
              {model.name}
            </SelectItem>
          ))}
          {unlisted !== null && !typing && <SelectItem value={MODEL + unlisted}>{toVisible(unlisted)}</SelectItem>}
          <SelectItem value={OTHER}>{t("providers.models.other")}</SelectItem>
        </SelectContent>
      </Select>
      {typing && (
        <div ref={otherRef}>
          {renderOther({
            label: t("providers.models.otherLabel", { provider: t(`providers.cliNames.${provider}`) }),
            placeholder: t("providers.models.otherPlaceholder"),
            close,
          })}
        </div>
      )}
    </div>
  );
}
