import type { Translated } from "@/shared/i18n";
import type { sessionStatusEn } from "./en";

export const sessionStatusEs: Translated<typeof sessionStatusEn> = {
  state: {
    starting: "Iniciando",
    running: "En ejecución",
    working: "Trabajando",
    background: "Trabajando en segundo plano",
    idle: "Inactiva",
    exited: "Terminó (código {{code}})",
    failed: "Falló: {{reason}}",
    interrupted: "Interrumpida (la app se cerró)",
    waiting: {
      permission: "Esperando tu permiso",
      question: "Esperando tu respuesta",
      planApproval: "Esperando que apruebes el plan",
      unknown: "Te está esperando",
      subagent: "Un subagente te espera",
    },
  },
  failure: {
    cwdMissing: "la carpeta {{path}} ya no existe",
    providerNotInstalled: "{{provider}} no está instalado",
    spawnFailed: "no se pudo iniciar su CLI",
  },
  notification: {
    permission: "Necesita tu permiso para usar una herramienta",
    question: "Tiene una pregunta para ti",
    planApproval: "Quiere que apruebes su plan",
    waiting: "Te está esperando",
    finished: "Terminó su turno",
  },
};
