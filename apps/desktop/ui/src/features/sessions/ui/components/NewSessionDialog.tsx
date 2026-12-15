import { useDialogOverlay } from "@/shared/state/overlays";
import { Dialog } from "@/shared/ui/atoms/dialog";
import { useSessionsUiStore } from "../stores/sessionsUiStore";
import { NewSessionForm } from "./NewSessionForm";

/**
 * New session (`Ctrl+Shift+T`, a project's "+" or menu): provider, name (the default one, selected), project (the one
 * it opened for, else the active one), its own worktree when the project's worktree mode is Ask
 * (a checkbox) or Create (named from the project's template, editable), and launch options
 * (prefilled with the last ones used for that project and provider).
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
