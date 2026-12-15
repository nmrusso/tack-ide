import type { RunConfiguration, RunConfigurationInput } from "@/features/runs/domain/types";

/** A run configuration as its form edits it (every field as typed). */
export interface RunConfigurationForm {
  /** `null` for a new one. */
  key: string | null;
  name: string;
  command: string;
  cwd: string;
  env: { id: string; name: string; value: string }[];
  portVar: string;
  portDefault: string;
  urlPattern: string;
}

export type RunFormProblem = "required" | "invalidPort";

export function emptyRunForm(): RunConfigurationForm {
  return { key: null, name: "", command: "", cwd: "", env: [], portVar: "", portDefault: "", urlPattern: "" };
}

export function formOfConfiguration(configuration: RunConfiguration): RunConfigurationForm {
  return {
    key: configuration.key,
    name: configuration.name,
    command: configuration.command,
    cwd: configuration.cwd,
    env: configuration.env.map((variable) => ({ id: crypto.randomUUID(), ...variable })),
    portVar: configuration.port?.var ?? "",
    portDefault: configuration.port ? String(configuration.port.defaultPort) : "",
    urlPattern: configuration.urlPattern ?? "",
  };
}

/** What is wrong with the form before the backend sees it, or `null`. */
export function runFormProblem(form: RunConfigurationForm): RunFormProblem | null {
  if (form.name.trim() === "" || form.command.trim() === "") return "required";
  if (form.portVar.trim() !== "") {
    const port = Number(form.portDefault);
    if (!Number.isInteger(port) || port < 1 || port > 65535) return "invalidPort";
  }
  return null;
}

/** The form as the backend saves it (empty variables dropped, a port only with its variable). */
export function inputOfForm(projectId: string, form: RunConfigurationForm): RunConfigurationInput {
  const portVar = form.portVar.trim();
  return {
    projectId,
    key: form.key,
    name: form.name.trim(),
    command: form.command.trim(),
    cwd: form.cwd.trim(),
    env: form.env.filter((v) => v.name.trim() !== "").map((v) => ({ name: v.name.trim(), value: v.value })),
    port: portVar === "" ? null : { var: portVar, defaultPort: Number(form.portDefault) },
    urlPattern: form.urlPattern.trim() === "" ? null : form.urlPattern.trim(),
  };
}
