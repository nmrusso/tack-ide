import { Copy, ExternalLink, FolderOpen } from "lucide-react";
import type { ComponentProps, ComponentType } from "react";
import { useTranslation } from "react-i18next";
import type { DropdownMenuItem } from "@/shared/ui/atoms/dropdown-menu";
import { opensWithSystem } from "../../domain/systemDocuments";
import type { SessionDocument } from "../../domain/types";
import { copyDocumentPath, openWithSystem, revealDocument } from "../actions/documentActions";

interface DocumentMenuItemsProps {
  sessionId: string;
  document: SessionDocument;
  /** The item of the menu they are in: the context menu's, or the "⋯" button's. */
  Item: ComponentType<Pick<ComponentProps<typeof DropdownMenuItem>, "disabled" | "onSelect" | "children">>;
}

/** What can be done with a document besides opening it. One that is gone only has its path left. */
export function DocumentMenuItems({ sessionId, document, Item }: DocumentMenuItemsProps) {
  const { t } = useTranslation();
  const { path, missing } = document;
  return (
    <>
      {opensWithSystem(path) && (
        <Item
          disabled={missing}
          onSelect={() => {
            void openWithSystem(sessionId, path);
          }}
        >
          <ExternalLink aria-hidden />
          {t("documents.menu.openWithSystem")}
        </Item>
      )}
      <Item
        disabled={missing}
        onSelect={() => {
          void revealDocument(sessionId, path);
        }}
      >
        <FolderOpen aria-hidden />
        {t("documents.menu.reveal")}
      </Item>
      <Item
        onSelect={() => {
          void copyDocumentPath(path);
        }}
      >
        <Copy aria-hidden />
        {t("documents.menu.copyPath")}
      </Item>
    </>
  );
}
