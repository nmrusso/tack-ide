import type { Translated } from "@/shared/i18n";
import type { resourcesEn } from "./en";

export const resourcesEs: Translated<typeof resourcesEn> = {
  button: {
    label: "Recursos",
    total: "{{cpu}} · {{memory}}",
    withTotal: "Recursos: {{cpu}} de CPU ({{cores}}), {{memory}} de memoria",
    withTotalNoCpu: "Recursos: {{cpu}} de CPU, {{memory}} de memoria",
  },
  popover: {
    title: "Recursos",
    description: "CPU y memoria de los procesos de cada sesión, medidos cada 2 segundos mientras esto está abierto.",
    measuring: "Midiendo…",
    total: "Total",
    cpuNote_one: "La CPU es una parte del equipo entero: 100% = su {{count}} núcleo ocupado.",
    cpuNote_other: "La CPU es una parte del equipo entero: 100% = sus {{count}} núcleos ocupados.",
    memoryNote: "La memoria cuenta una sola vez las bibliotecas compartidas.",
  },
  cores_one: "{{cores}} de {{count}} núcleo",
  cores_other: "{{cores}} de {{count}} núcleos",
  columns: {
    name: "Sesión",
    cpu: "CPU",
    memory: "Memoria",
    processes: "Procesos",
    trend: "Desde que se abrió",
  },
  sortBy: "Ordenar por {{column}}",
  sortedBy: "{{column}}, de mayor a menor",
  rows: {
    app: "Esta app",
    appHint: "Ventana, webview, servidores de lenguaje y otros ayudantes",
    terminal: "Terminal",
    terminalOf: "Terminal de {{session}}",
    notRunning: "No está corriendo",
    goTo: "Ir a {{name}}",
    showTop: "Mostrar los procesos que más consumen de {{name}}",
    hideTop: "Ocultar los procesos que más consumen de {{name}}",
    topLabel: "Procesos que más consumen de {{name}}",
    pid: "PID {{pid}}",
    noProcesses: "Sin procesos",
  },
  shortcuts: {
    open: "Recursos (CPU y memoria por sesión)",
  },
  settings: {
    totalRefresh: "CPU y memoria total en el botón de Recursos",
    totalRefreshHint: "Cada cuánto se mide en segundo plano. Apagado: solo mientras Recursos está abierto.",
    off: "Apagado",
    every_one: "Cada {{count}} segundo",
    every_other: "Cada {{count}} segundos",
    everyMinute_one: "Cada minuto",
    everyMinute_other: "Cada {{count}} minutos",
  },
};
