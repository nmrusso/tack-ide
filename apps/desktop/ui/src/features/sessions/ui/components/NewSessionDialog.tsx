import { useDialogOverlay } from "@/shared/state/overlays";
import { Dialog } from "@/shared/ui/atoms/dialog";
import { useSessionsUiStore } from "../stores/sessionsUiStore";
import { NewSessionForm } from "./NewSessionForm";

/**
 * New session (`Ctrl+Shift+T`, a project's "+" or menu): provider, project (asked, the active one
 * chosen, unless it opened for one: the title names that one), its own worktree when the project's
 * worktree mode is Ask (a checkbox) or Create (named from the project's template, editable), and
 * launch options (prefilled with the last ones used for that project and provider). The name is not
 * asked: the session gets its default one and is renamed later.
 */
export function NewSessionDialog() {
  const open = useSessionsUiStore((s) => s.dialogOpen);
  const setOpen = useSessionsUiStore((s) => s.setDialogOpen);
  useDialogOverlay("new-session", open);

  return (
    <Dialog open={open} onOpenChange={setOpen}>
      {open && (
        <NewSessionForm
          onCreated={() => {
            setOpen(false);
          }}
        />
      )}
    </Dialog>
  );
}
