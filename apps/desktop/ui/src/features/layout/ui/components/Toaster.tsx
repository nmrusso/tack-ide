import { useState } from "react";
import { useTranslation } from "react-i18next";
import { useOverlay } from "@/shared/state/overlays";
import { useToastsStore } from "@/shared/state/toasts";
import { Toaster as ToasterView } from "@/shared/ui/organisms/toaster";

/** The app's toasts (`useToastsStore`) in the `Toaster` organism, each dismissable. */
export function Toaster() {
  const { t } = useTranslation();
  const toasts = useToastsStore((s) => s.toasts);
  const dismiss = useToastsStore((s) => s.dismiss);
  const [element, setElement] = useState<HTMLElement | null>(null);
  // Toasts over a native preview would be drawn under it: it hides while they cross it.
  useOverlay("toasts", toasts.length > 0 && element !== null, element);
  return (
    <ToasterView
      ref={setElement}
      label={t("layout.toasts.label")}
      dismissLabel={t("layout.toasts.dismiss")}
      toasts={toasts}
      onDismiss={dismiss}
    />
  );
}
