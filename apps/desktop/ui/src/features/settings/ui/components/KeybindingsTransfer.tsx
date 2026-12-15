import { useRef, useState } from "react";
import { useTranslation } from "react-i18next";
import { DialogBoundary } from "@/features/layout";
import { useCopyToClipboard } from "@/shared/hooks/useCopyToClipboard";
import { formatList } from "@/shared/lib/list";
import { Button } from "@/shared/ui/atoms/button";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from "@/shared/ui/atoms/dialog";
import { exportKeybindings, parseKeybindingsImport } from "./keybindingsJson";
import { useSettingsSave } from "../hooks/useSettingsSave";

type Overrides = Readonly<Partial<Record<string, string | null>>>;

const TEXTAREA =
  "h-56 w-full resize-none rounded-md border border-input bg-transparent p-2 font-mono text-xs outline-none focus-visible:ring-[3px] focus-visible:ring-ring/50";

function ExportBody({ keybindings }: { keybindings: Overrides }) {
  const { t } = useTranslation();
  const text = exportKeybindings(keybindings);
  const { copied, copy } = useCopyToClipboard();
  return (
    <>
      <DialogHeader>
        <DialogTitle>{t("settings.keyboard.exportTitle")}</DialogTitle>
        <DialogDescription>{t("settings.keyboard.exportHint")}</DialogDescription>
      </DialogHeader>
      <textarea
        readOnly
        aria-label={t("settings.keyboard.exportTitle")}
        value={text}
        onFocus={(event) => {
          event.currentTarget.select();
        }}
        className={TEXTAREA}
      />
      <DialogFooter>
        <Button
          type="button"
          size="sm"
          onClick={() => {
            void copy(text);
          }}
        >
          {copied ? t("settings.keyboard.copied") : t("settings.keyboard.copy")}
        </Button>
      </DialogFooter>
    </>
  );
}

function ImportBody({ onDone }: { onDone: () => void }) {
  const { t, i18n } = useTranslation();
  const save = useSettingsSave();
  const fileRef = useRef<HTMLInputElement>(null);
  const [text, setText] = useState("");
  const [error, setError] = useState<string | null>(null);
  const [skipped, setSkipped] = useState<string[] | null>(null);

  const importText = () => {
    const parsed = parseKeybindingsImport(text);
    if (!parsed.ok) {
      setError(t("settings.keyboard.importInvalid"));
      return;
    }
    void save({ keybindings: { replaceAll: true, set: parsed.keybindings } }).then((refused) => {
      if (refused) setError(refused);
      else if (parsed.skipped.length > 0) setSkipped(parsed.skipped);
      else onDone();
    });
  };

  return (
    <>
      <DialogHeader>
        <DialogTitle>{t("settings.keyboard.importTitle")}</DialogTitle>
        <DialogDescription>{t("settings.keyboard.importHint")}</DialogDescription>
      </DialogHeader>
      <textarea
        aria-label={t("settings.keyboard.importText")}
        value={text}
        spellCheck={false}
        onChange={(event) => {
          setText(event.target.value);
          setError(null);
        }}
        className={TEXTAREA}
      />
      <input
        ref={fileRef}
        type="file"
        accept=".json,application/json"
        hidden
        onChange={(event) => {
          const file = event.target.files?.[0];
          event.target.value = "";
          if (!file) return;
          file.text().then(setText, (failure: unknown) => {
            console.warn("cannot read the shortcuts file", failure);
          });
        }}
      />
      {error && (
        <p role="alert" className="text-xs text-destructive">
          {error}
        </p>
      )}
      {skipped && (
        <p role="status" className="text-xs text-muted-foreground">
          {t("settings.keyboard.importSkipped", { ids: formatList(skipped, i18n.language, "unit") })}
        </p>
      )}
      <DialogFooter className="sm:justify-between">
        <Button
          type="button"
          variant="ghost"
          size="sm"
          onClick={() => {
            fileRef.current?.click();
          }}
        >
          {t("settings.keyboard.chooseFile")}
        </Button>
        {skipped ? (
          <Button type="button" size="sm" onClick={onDone}>
            {t("settings.keyboard.close")}
          </Button>
        ) : (
          <Button type="button" size="sm" disabled={!text.trim()} onClick={importText}>
            {t("settings.keyboard.importAction")}
          </Button>
        )}
      </DialogFooter>
    </>
  );
}

/** Export / Import of the shortcut changes as JSON (Settings → Keyboard). */
export function KeybindingsTransfer({ keybindings }: { keybindings: Overrides }) {
  const { t } = useTranslation();
  const [open, setOpen] = useState<"export" | "import" | null>(null);
  const close = () => {
    setOpen(null);
  };
  return (
    <>
      <Button
        type="button"
        variant="outline"
        size="sm"
        onClick={() => {
          setOpen("export");
        }}
      >
        {t("settings.keyboard.export")}
      </Button>
      <Button
        type="button"
        variant="outline"
        size="sm"
        onClick={() => {
          setOpen("import");
        }}
      >
        {t("settings.keyboard.import")}
      </Button>
      <Dialog
        open={open !== null}
        onOpenChange={(next) => {
          if (!next) close();
        }}
      >
        <DialogContent closeLabel={t("settings.keyboard.close")} className="sm:max-w-xl">
          <DialogBoundary resetKeys={[open]}>
            {open === "export" && <ExportBody keybindings={keybindings} />}
            {open === "import" && <ImportBody onDone={close} />}
          </DialogBoundary>
        </DialogContent>
      </Dialog>
    </>
  );
}
