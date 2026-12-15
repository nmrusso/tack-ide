import type { Translated } from "@/shared/i18n";
import type { workbenchEn } from "./en";

/** Spanish strings of the `workbench` feature (the pane grid), mounted under `workbench`. */
export const workbenchEs: Translated<typeof workbenchEn> = {
  main: {
    empty: "No hay ninguna sesión abierta",
  },
  panes: {
    label: "Paneles",
    empty: "Panel vacío",
    emptyHint: "Elige una sesión en la barra lateral o arrástrala aquí.",
    close: "Cerrar panel",
    closeNamed: "Cerrar el panel de {{name}}",
    maximize: "Maximizar el panel",
    restore: "Restaurar el panel",
    drop: {
      center: "Mostrar aquí",
      left: "Dividir a la izquierda",
      right: "Dividir a la derecha",
      top: "Dividir arriba",
      bottom: "Dividir abajo",
    },
  },
};
