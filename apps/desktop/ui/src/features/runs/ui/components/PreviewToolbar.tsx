import { ArrowLeft, ArrowRight, Crosshair, MessageSquareText, RotateCw, SquareDashedMousePointer } from "lucide-react";
import { useState, type RefObject } from "react";
import { useTranslation } from "react-i18next";
import { useShortcutTitle } from "@/shared/shortcuts";
import { Button } from "@/shared/ui/atoms/button";
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from "@/shared/ui/atoms/select";
import type { PreviewState, PreviewWidth } from "../../domain/previews";
import { navigate, togglePicking } from "../actions/previewActions";
import { usePreviewsStore } from "../stores/previewsStore";

const WIDTHS: readonly PreviewWidth[] = ["fill", "mobile", "tablet", "desktop"];

function isWidth(value: string): value is PreviewWidth {
  return (WIDTHS as readonly string[]).includes(value);
}

/** The URL bar: the page the preview is on; Enter takes it to the address typed (loopback only). */
function AddressBar({ preview, inputRef }: { preview: PreviewState | undefined; inputRef: RefObject<HTMLInputElement | null> }) {
  const { t } = useTranslation();
  const [draft, setDraft] = useState<string | null>(null);
  const shown = draft ?? preview?.url ?? "";
  return (
    // At least room for a URL: the tools wrap below it in a narrow pane.
    <form
      className="flex min-w-48 flex-1 basis-48"
      onSubmit={(event) => {
        event.preventDefault();
        if (!preview || draft === null || draft.trim() === "") return;
        navigate(preview.id, { kind: "url", url: draft.trim() });
        setDraft(null);
      }}
    >
      <input
        ref={inputRef}
        aria-label={t("runs.preview.address")}
        value={shown}
        disabled={!preview}
        spellCheck={false}
        onChange={(event) => {
          setDraft(event.target.value);
        }}
        onBlur={() => {
          setDraft(null);
        }}
        className="h-6 min-w-0 flex-1 rounded-md border border-input bg-transparent px-2 font-mono text-[11px] outline-none focus-visible:border-ring disabled:opacity-50 dark:bg-input/30"
      />
    </form>
  );
}

/** Back, forward, reload, the URL bar, the width, then Element / Capture / Annotations (n). */
export function PreviewToolbar({
  projectId,
  preview,
  annotationsOpen,
  onToggleAnnotations,
  count,
  addressRef,
}: {
  projectId: string;
  preview: PreviewState | undefined;
  annotationsOpen: boolean;
  onToggleAnnotations: () => void;
  count: number;
  addressRef: RefObject<HTMLInputElement | null>;
}) {
  const { t } = useTranslation();
  const width = usePreviewsStore((s) => s.widths[projectId] ?? "fill");
  const elementLabel = t("runs.preview.elementLabel");
  const elementTitle = useShortcutTitle(elementLabel, "preview.elementMode");
  const picking = preview?.picking ?? null;
  const canCapture = preview?.canCapture ?? false;
  const captureTitle = preview && !canCapture ? t("runs.preview.captureUnavailable") : t("runs.preview.captureLabel");
  const nav = (kind: "back" | "forward" | "reload") => {
    if (preview) navigate(preview.id, { kind });
  };
  return (
    <div role="toolbar" aria-label={t("runs.preview.label")} className="flex min-w-0 shrink-0 flex-wrap items-center gap-1 border-b border-border px-1.5 py-1">
      <Button variant="ghost" size="icon-xs" aria-label={t("runs.preview.back")} title={t("runs.preview.back")} disabled={!preview?.canGoBack} onClick={() => { nav("back"); }}>
        <ArrowLeft aria-hidden />
      </Button>
      <Button variant="ghost" size="icon-xs" aria-label={t("runs.preview.forward")} title={t("runs.preview.forward")} disabled={!preview?.canGoForward} onClick={() => { nav("forward"); }}>
        <ArrowRight aria-hidden />
      </Button>
      <Button variant="ghost" size="icon-xs" aria-label={t("runs.preview.reload")} title={t("runs.preview.reload")} disabled={!preview} onClick={() => { nav("reload"); }}>
        <RotateCw aria-hidden />
      </Button>
      <AddressBar key={preview?.id ?? "none"} preview={preview} inputRef={addressRef} />
      <Select
        value={width}
        onValueChange={(value) => {
          if (isWidth(value)) usePreviewsStore.getState().setWidth(projectId, value);
        }}
      >
        <SelectTrigger size="sm" aria-label={t("runs.preview.width")} title={t("runs.preview.width")} className="h-6 w-auto max-w-36 text-[11px]">
          <SelectValue />
        </SelectTrigger>
        <SelectContent>
          {WIDTHS.map((value) => (
            <SelectItem key={value} value={value} className="text-xs">
              {t(`runs.preview.widths.${value}`)}
            </SelectItem>
          ))}
        </SelectContent>
      </Select>
      <span aria-hidden className="mx-0.5 h-4 w-px bg-border" />
      <Button
        variant={picking === "element" ? "secondary" : "ghost"}
        size="xs"
        aria-pressed={picking === "element"}
        aria-label={elementLabel}
        title={elementTitle}
        disabled={!preview}
        onClick={() => {
          if (preview) void togglePicking(preview.id, "element");
        }}
      >
        <Crosshair aria-hidden />
        {t("runs.preview.element")}
      </Button>
      <Button
        variant={picking === "region" ? "secondary" : "ghost"}
        size="xs"
        aria-pressed={picking === "region"}
        aria-label={t("runs.preview.captureLabel")}
        title={captureTitle}
        disabled={!preview || !canCapture}
        onClick={() => {
          if (preview) void togglePicking(preview.id, "region");
        }}
      >
        <SquareDashedMousePointer aria-hidden />
        {t("runs.preview.capture")}
      </Button>
      <Button
        variant={annotationsOpen ? "secondary" : "ghost"}
        size="xs"
        aria-pressed={annotationsOpen}
        aria-label={t("runs.preview.annotationsLabel")}
        title={t("runs.preview.annotationsLabel")}
        onClick={onToggleAnnotations}
      >
        <MessageSquareText aria-hidden />
        {t("runs.preview.annotations", { count })}
      </Button>
    </div>
  );
}
