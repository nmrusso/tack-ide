import { describe, expect, it } from "vitest";
import { runConfiguration } from "@/features/runs/domain/runs.fixtures";
import { emptyRunForm, formOfConfiguration, inputOfForm, runFormProblem } from "./runConfigurationForm";

describe("run configuration form", () => {
  it("needs a name and a command, and a port from 1 to 65535 with its variable", () => {
    expect(runFormProblem(emptyRunForm())).toBe("required");
    const form = { ...emptyRunForm(), name: "web", command: "pnpm dev" };
    expect(runFormProblem(form)).toBeNull();
    expect(runFormProblem({ ...form, portVar: "PORT", portDefault: "" })).toBe("invalidPort");
    expect(runFormProblem({ ...form, portVar: "PORT", portDefault: "70000" })).toBe("invalidPort");
    expect(runFormProblem({ ...form, portVar: "PORT", portDefault: "5173" })).toBeNull();
    // No variable: the default port is not asked for.
    expect(runFormProblem({ ...form, portDefault: "x" })).toBeNull();
  });

  it("saves trimmed fields, named variables only, a port only with its variable", () => {
    const form = {
      ...emptyRunForm(),
      name: " web ",
      command: " pnpm dev ",
      cwd: " apps/web ",
      env: [
        { id: "1", name: "NODE_ENV", value: "development" },
        { id: "2", name: " ", value: "dropped" },
      ],
      portVar: "PORT",
      portDefault: "5173",
      urlPattern: " ",
    };
    expect(inputOfForm("p-alpha", form)).toEqual({
      projectId: "p-alpha",
      key: null,
      name: "web",
      command: "pnpm dev",
      cwd: "apps/web",
      env: [{ name: "NODE_ENV", value: "development" }],
      port: { var: "PORT", defaultPort: 5173 },
      urlPattern: null,
    });
    expect(inputOfForm("p-alpha", { ...form, portVar: "" }).port).toBeNull();
  });

  it("edits a configuration as it is, keeping its key (a detected one is changed, not copied)", () => {
    const form = formOfConfiguration(
      runConfiguration({
        key: "package@apps/web:dev",
        name: "web: dev",
        cwd: "apps/web",
        env: [{ name: "A", value: "1" }],
        port: { var: "PORT", defaultPort: 3000 },
        urlPattern: "Local: (http\\S+)",
      }),
    );
    expect(form).toMatchObject({ key: "package@apps/web:dev", portVar: "PORT", portDefault: "3000", urlPattern: "Local: (http\\S+)" });
    expect(inputOfForm("p-alpha", form)).toMatchObject({ key: "package@apps/web:dev", env: [{ name: "A", value: "1" }] });
  });
});
