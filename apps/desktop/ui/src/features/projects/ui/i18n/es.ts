import type { Translated } from "@/shared/i18n";
import type { projectsEn } from "./en";

/**
 * Spanish strings of the `projects` feature, mounted under `projects`: the project list
 * and errors, `recent` (recent projects), `trust` (folder trust) and `worktrees` (TECHNICAL.md §3.5: worktree labels, the
 * context selector, project settings, the New session dialog's worktree fields).
 */
export const projectsEs: Translated<typeof projectsEn> = {
  openFolder: "Abrir carpeta…",
  opening: "Abriendo…",
  welcome: {
    title: "Te damos la bienvenida",
    body: "Abre una carpeta para empezar. Cada carpeta es un proyecto, y sus sesiones arrancan en su raíz.",
  },
  list: {
    label: "Proyectos abiertos",
  },
  group: {
    expand: "Expandir {{name}}",
    collapse: "Contraer {{name}}",
    close: "Cerrar el proyecto {{name}}",
    noSessions: "Todavía no hay sesiones",
  },
  menu: {
    label: "Proyecto {{name}}",
    close: "Cerrar proyecto",
    settings: "Configuración del proyecto…",
  },
  errors: {
    openTitle: "No se pudo abrir la carpeta",
    closeTitle: "No se pudo cerrar el proyecto",
    dismiss: "Descartar",
    invalidInput: "Esa no es una ruta de carpeta válida.",
    pathNotFound: "La carpeta no existe.",
    notADirectory: "Esa ruta no es una carpeta.",
    inaccessible: "No se puede leer la carpeta. Revisa sus permisos.",
    notFound: "Ese proyecto ya no está abierto.",
    notAGitRepository: "La carpeta no es un repositorio git, así que no tiene worktrees.",
    worktreeNameTaken: "Ya existe un worktree o una rama con ese nombre.",
    worktreesFolderLinked:
      "La carpeta .claude o .claude/worktrees del proyecto es un enlace, así que el worktree se crearía en otro lugar. Reemplázala por una carpeta real, o elimina el enlace, e inténtalo de nuevo.",
    worktreeOutsideProject:
      "El worktree quedó fuera del proyecto. No se borró nada: búscalo con git worktree list y, si no lo necesitas, quítalo con git worktree remove.",
    git: "Git no pudo hacerlo. Revisa el repositorio e inténtalo de nuevo.",
    unexpected: "Algo salió mal. Inténtalo de nuevo.",
    storageReadOnly: "No se pueden guardar cambios: los datos de la app son de solo lectura en esta ejecución.",
    storage: "No se pudo guardar el cambio. Inténtalo de nuevo.",
    internal: "Algo salió mal. Inténtalo de nuevo.",
  },
  recent: {
    title: "Proyectos recientes",
    open: "Abierto ahora",
    lastOpened: "Abierto por última vez {{when}}",
  },
  trust: {
    offer: {
      action: "Confiar en el proyecto…",
      noProject: "Esta carpeta no está en ningún proyecto. Ábrela como proyecto para poder confiar en ella.",
    },
    confirm: {
      title: "¿Confiar en {{project}}?",
      body: "Los servidores de lenguaje podrán ejecutar el código del proyecto, y el asistente de código podrá cargar su configuración y sus hooks, que pueden ejecutar comandos. Cuando la app lea los cambios, git podrá ejecutar programas que el proyecto configura y descargar los archivos que le falten.",
      scope: "Esto incluye la carpeta del proyecto y sus worktrees, y puedes revertirlo en Configuración del proyecto. Las sesiones de agentes que inicias no dependen de esto.",
      accept: "Confiar en el proyecto",
      cancel: "Cancelar",
    },
    settings: {
      trusted: "Confías en este proyecto",
      trustedHint: "Los servidores de lenguaje pueden ejecutar su código, el asistente de código puede cargar su configuración y sus hooks, y git puede ejecutar programas que el proyecto configura y descargar los archivos que falten cuando la app lee los cambios.",
      untrusted: "Todavía no confías en este proyecto",
      untrustedHint: "Los servidores de lenguaje que ejecutarían su código quedan apagados, el asistente de código no carga su configuración ni sus hooks, y git no ejecuta programas que el proyecto configura ni descarga los archivos que falten, así que la lista de cambios puede ser inexacta o no cargar. Todo lo demás funciona igual.",
      scope: "Esto incluye la carpeta del proyecto y sus worktrees. Las sesiones de agentes que inicias no dependen de esto.",
      trust: "Confiar en el proyecto…",
      revoke: "Dejar de confiar",
    },
  },
  worktrees: {
    context: {
      trigger: "Contexto: {{name}}",
      auto: "Automático",
      autoNow: "Automático ({{name}})",
      pinned: "Fijado: {{name}}",
      pinnedBadge: "Fijado",
      autoTooltip:
        "Automático: donde trabaja la sesión o el subagente seleccionado, ahora {{name}}. Elige otro worktree para verlo.",
      pinnedTooltip: "Fijado en {{name}}: estás viendo otro worktree. Seleccionar una sesión o un subagente vuelve a Automático.",
      lockedTooltip: "{{owner}} trabaja en {{name}}: los paneles lo muestran. Selecciona otra fila en la barra lateral para cambiar.",
      active: "activo",
      backTo: "Volver a {{name}}",
      backToAuto: "Volver a Automático",
      backTooltip: "Volver a Automático: {{name}}",
      origin: {
        launched: "Donde se inició la sesión",
        restored: "Ubicación restaurada: donde se inició la sesión",
        cd: "Movida por el agente de la sesión: cd a {{name}}",
        enterWorktree: "Movida por el agente de la sesión: entró en {{name}}",
        exitWorktree: "Movida por el agente de la sesión: salió de su worktree a {{name}}",
        tool: "Movida por el agente de la sesión ({{tool}}) a {{name}}",
        agent: "Movida por el agente de la sesión a {{name}}",
        process: "Movida por el proceso de la sesión a {{name}}",
        at: "{{why}} · {{time}}",
      },
    },
    settings: {
      title: "Configuración del proyecto",
      dialogDescription: "Configuración de {{project}}.",
      pages: "Páginas",
      sections: {
        worktrees: "Worktrees",
        artifacts: "Artefactos",
        run: "Ejecutar",
        trust: "Confianza",
      },
      description: "Cómo empiezan las sesiones nuevas de {{project}}.",
      mode: "Worktree para sesiones nuevas",
      modes: {
        off: "Desactivado",
        create: "Crear siempre uno",
        ask: "Preguntar cada vez",
      },
      modeHints: {
        off: "Las sesiones empiezan en la raíz del proyecto.",
        create: "Cada sesión nueva tiene su propio worktree en .claude/worktrees/, en una rama nueva.",
        ask: "El diálogo de nueva sesión ofrece crear uno.",
      },
      template: "Nombre del worktree",
      templateHint: "Texto más {session} (el nombre de la sesión) y {provider} (claude o codex).",
      invalidTemplate: "La plantilla del nombre solo puede tener texto, {session} y {provider} (letras, dígitos, -, _ y .).",
      save: "Guardar",
      saving: "Guardando…",
      cancel: "Cancelar",
    },
    dialog: {
      create: "Crear un worktree",
      createHint: "Inicia la sesión en un worktree nuevo en .claude/worktrees/, en una rama nueva.",
      always: "Este proyecto crea un worktree para cada sesión nueva.",
      name: "Nombre del worktree",
      namePlaceholder: "A partir del nombre de la sesión",
    },
    session: {
      worksIn: "Trabaja en {{name}}",
      workedIn: "Trabajó en {{name}}",
    },
    agent: {
      worksIn: "Trabaja en {{name}}",
    },
    moved: {
      keptUnsaved: "{{name}} tiene cambios sin guardar, así que sigue abierto en {{folder}}.",
    },
  },
};
