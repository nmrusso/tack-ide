import { useTranslation } from "react-i18next";
import { ContextMenu } from "radix-ui";
import { KeyHint, type ShortcutId } from "@/shared/shortcuts";
import type { TreeMenu } from "../hooks/useTreeMenu";

/** The tree's context menu: on an entry (`menu.menuTarget`) or on the root's empty space. */
export function FileTreeMenu({ menu }: { menu: TreeMenu }) {
  const { t } = useTranslation();
  const { menuTarget: target, menuAction } = menu;
  return (
    <ContextMenu.Portal>
      <ContextMenu.Content
        className="z-50 min-w-48 rounded-md border border-border bg-popover p-1 text-xs text-popover-foreground shadow-md"
        onCloseAutoFocus={menu.menuClosed}
      >
        <MenuItem
          label={t("files.menu.newFile")}
          shortcut="files.newFile"
          onSelect={menuAction(() => void menu.startCreate("newFile", target), true)}
        />
        <MenuItem
          label={t("files.menu.newFolder")}
          shortcut="files.newFolder"
          onSelect={menuAction(() => void menu.startCreate("newFolder", target), true)}
        />
        {target && (
          <>
            <ContextMenu.Separator className="my-1 h-px bg-border" />
            <MenuItem
              label={t("files.menu.rename")}
              shortcut="files.rename"
              onSelect={menuAction(() => {
                menu.startRename(target);
              }, true)}
            />
            <MenuItem
              label={t("files.menu.duplicate")}
              shortcut="files.duplicate"
              onSelect={menuAction(() => {
                menu.duplicate(target);
              })}
            />
            <MenuItem
              label={t("files.menu.delete")}
              shortcut="files.delete"
              onSelect={menuAction(() => {
                menu.startDelete(target);
              }, target.kind === "directory")}
            />
            <ContextMenu.Separator className="my-1 h-px bg-border" />
            <MenuItem
              label={t("files.menu.copyPath")}
              onSelect={menuAction(() => {
                menu.copyPath(target, false);
              })}
            />
            <MenuItem
              label={t("files.menu.copyRelativePath")}
              onSelect={menuAction(() => {
                menu.copyPath(target, true);
              })}
            />
          </>
        )}
        <ContextMenu.Separator className="my-1 h-px bg-border" />
        <MenuItem
          label={t("files.menu.reveal")}
          onSelect={menuAction(() => {
            menu.reveal(target);
          })}
        />
      </ContextMenu.Content>
    </ContextMenu.Portal>
  );
}

function MenuItem({ label, shortcut, onSelect }: { label: string; shortcut?: ShortcutId; onSelect: () => void }) {
  return (
    <ContextMenu.Item
      onSelect={onSelect}
      className="flex cursor-default items-center justify-between gap-4 rounded-sm px-2 py-1 outline-none select-none data-[highlighted]:bg-accent data-[highlighted]:text-accent-foreground"
    >
      <span>{label}</span>
      {shortcut && <KeyHint shortcut={shortcut} />}
    </ContextMenu.Item>
  );
}
