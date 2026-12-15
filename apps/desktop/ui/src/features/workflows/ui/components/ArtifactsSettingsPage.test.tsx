import { fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { StrictMode } from "react";
import { beforeEach, describe, expect, it, vi } from "vitest";
import type { ProjectView, WorkflowPreviewView_Serialize } from "@/bindings";
import { workContext } from "@/features/projects/testing";
import { i18n } from "@/shared/i18n";
import { installFakeResizeObserver } from "@/shared/testing/fakeResizeObserver";
import * as api from "@/features/workflows/adapters/workflowsApi";
import {
  detectedSetup,
  installFakeBackend,
  presetProfileOf,
  PROJECT_ID,
  REPO_FILE,
  ROOT,
  sddBackend,
  type FakeWorkflowsBackend,
} from "@/features/workflows/adapters/workflowsApi.fake";
import { paste } from "@/shared/testing/paste";
import { settle } from "@/shared/testing/settle";
import { ArtifactsSettingsPage } from "./ArtifactsSettingsPage";

vi.mock("@/features/workflows/adapters/workflowsApi", async (importOriginal) => {
  const fake = await import("@/features/workflows/adapters/workflowsApi.fake");
  return fake.mockWorkflowsApi(importOriginal);
});

let backend: FakeWorkflowsBackend;
const onEditFile = vi.fn();

const sdd = () => presetProfileOf("sdd");
const here = { root: ROOT, branch: null };
const alpha: ProjectView = { id: PROJECT_ID, name: "alpha", root: ROOT, worktreeMode: "off", worktreeNameTemplate: "{session}", trusted: true };

/** Project settings → Artifacts of `alpha`, as the workbench's dialog shows it: the work context is its root. */
function Page() {
  return <ArtifactsSettingsPage project={alpha} context={workContext({ projectId: PROJECT_ID, cwd: ROOT })} onEditFile={onEditFile} />;
}

/** The page, its setup loaded. */
async function renderPage() {
  const user = userEvent.setup();
  render(
    <StrictMode>
      <Page />
    </StrictMode>,
  );
  // Every loaded setup shows where its profile comes from (a repository file has no profile picker).
  await screen.findByRole("status", { name: "Where the profile comes from" });
  await settle();
  return { user };
}

/** The Artifacts page with Custom picked: an editable copy of the detected profile. */
async function editCustom() {
  const rendered = await renderPage();
  await rendered.user.click(page().getByRole("radio", { name: "Custom" }));
  return rendered;
}

/** Saves the Custom profile; returns the one profile the backend got, once it is stored in the app. */
async function saveCustom(user: ReturnType<typeof userEvent.setup>) {
  await user.click(page().getByRole("button", { name: "Save" }));
  await settle();
  expect(api.saveCustomProfile).toHaveBeenCalledTimes(1);
  expect(vi.mocked(api.saveCustomProfile).mock.calls[0]?.[0]).toBe(PROJECT_ID);
  expect(banner()).toHaveTextContent("Stored in the app");
  return vi.mocked(api.saveCustomProfile).mock.calls[0]?.[1];
}

const page = () => screen;
const banner = () => page().getByRole("status", { name: "Where the profile comes from" });
const previewList = () => page().getByRole("list", { name: "Preview of the artifacts" });

beforeEach(() => {
  installFakeResizeObserver();
  onEditFile.mockReset();
  backend = sddBackend();
  installFakeBackend(api, backend);
});

describe("project settings: Artifacts page", () => {
  it("opens with the detected convention and its preset picked", async () => {
    await renderPage();

    expect(banner()).toHaveTextContent("Detected: SDD");
    expect(page().getByRole("radio", { name: "SDD" })).toBeChecked();
    // A preset is shown read-only: Custom edits a copy.
    expect(page().getByRole("textbox", { name: "Path of artifact 1" })).toHaveValue(".CHANGELOG/{ticket}/PLAN.md");
    expect(page().getByRole("textbox", { name: "Path of artifact 1" })).toBeDisabled();
    expect(api.getSetup).toHaveBeenCalledWith(PROJECT_ID);
  });

  it("says when nothing is detected, with SDD offered", async () => {
    backend.setup = detectedSetup(null);
    await renderPage();

    expect(banner()).toHaveTextContent("Nothing detected");
    expect(page().getByRole("radio", { name: "SDD" })).toBeChecked();
  });

  it("saves a preset in the app", async () => {
    const { user } = await renderPage();

    await user.click(page().getByRole("radio", { name: "Spec Kit" }));
    expect(page().getByRole("textbox", { name: "Folder" })).toHaveValue("specs");
    await user.click(page().getByRole("button", { name: "Save" }));
    await settle();

    expect(api.savePreset).toHaveBeenCalledWith(PROJECT_ID, "specKit");
    expect(banner()).toHaveTextContent("Stored in the app: Spec Kit");
  });

  it("Custom edits a copy of the detected profile: renamed, it is saved in the app", async () => {
    const { user } = await editCustom();

    const name = page().getByRole("textbox", { name: "Name" });
    expect(name).toBeEnabled();
    await user.clear(name);
    await paste(user, name, "Team SDD");

    expect(await saveCustom(user)).toEqual({ ...sdd(), name: "Team SDD" });
  });

  it("Custom: artifacts removed, added, reordered and their glob switched", async () => {
    const { user } = await editCustom();

    await user.click(page().getByRole("button", { name: "Remove Tests" }));
    await user.click(page().getByRole("button", { name: "Add artifact" }));
    await paste(user, page().getByRole("textbox", { name: "Label of artifact 4" }), "Notes");
    await paste(user, page().getByRole("textbox", { name: "Path of artifact 4" }), "docs/{branch}/notes.md");
    await user.click(page().getByRole("button", { name: "Move Notes up" }));
    await user.click(page().getByRole("checkbox", { name: "Glob for artifact 4" }));

    const [plan, feature, , other] = sdd().artifacts;
    expect(await saveCustom(user)).toEqual({
      ...sdd(),
      artifacts: [
        plan,
        feature,
        { id: "", label: "Notes", pattern: "docs/{branch}/notes.md", isGlob: false, kind: "doc", markers: null },
        { ...other, isGlob: false },
      ],
    });
  });

  it("Custom: an artifact made a task list gets the default markers, which can be edited", async () => {
    const { user } = await editCustom();

    await user.click(page().getByRole("combobox", { name: "Kind of artifact 2" }));
    await user.click(await screen.findByRole("option", { name: "Task list" }));
    const inProgress = page().getByRole("textbox", { name: "In-progress marker of artifact 2" });
    expect(inProgress).toHaveValue("[>]");
    await user.clear(inProgress);
    await paste(user, inProgress, "[-]");

    const markers = { pending: "[ ]", inProgress: "[>]", done: "[x]", blocked: "[!]", section: null };
    const [plan, feature, ...rest] = sdd().artifacts;
    expect(await saveCustom(user)).toEqual({
      ...sdd(),
      artifacts: [plan, { ...feature, kind: "tasks", markers: { ...markers, inProgress: "[-]" } }, ...rest],
    });
  });

  it("Custom: a ticket link, and the feature from a folder", async () => {
    const { user } = await editCustom();

    await paste(user, page().getByRole("textbox", { name: "Ticket link" }), "https://tracker.example.com/{id}");
    await paste(user, page().getByRole("textbox", { name: "Folder" }), "specs");
    await user.click(page().getByRole("combobox", { name: "Pick the feature" }));
    await user.click(await screen.findByRole("option", { name: "The most recently changed one" }));

    expect(await saveCustom(user)).toEqual({
      ...sdd(),
      ticket: { fromBranch: sdd().ticket?.fromBranch, url: "https://tracker.example.com/{id}" },
      feature: { dir: "specs", from: "latest" },
    });
  });

  it("previews the profile live against the current context, missing artifacts dimmed", async () => {
    const { user } = await renderPage();

    await waitFor(() => {
      expect(api.preview).toHaveBeenCalledWith(PROJECT_ID, sdd(), here);
    });
    const preview = within(page().getByRole("region", { name: "Preview" }));
    expect(await preview.findByText("Branch m7-workflows")).toBeInTheDocument();
    expect(preview.getByText("Ticket m7-workflows")).toBeInTheDocument();
    const items = within(previewList()).getAllByRole("listitem");
    expect(items.map((item) => item.dataset.exists)).toEqual(["true", "false", "false", "false"]);
    expect(items[1]).toHaveTextContent(".CHANGELOG/m7-workflows/feature.md");
    expect(items[1]).toHaveTextContent("Not created yet");
    expect(items[3]).toHaveTextContent("No matching files");

    await user.click(page().getByRole("radio", { name: "Custom" }));
    await user.clear(page().getByRole("textbox", { name: "Path of artifact 2" }));
    await paste(user, page().getByRole("textbox", { name: "Path of artifact 2" }), "docs/feature.md");

    await waitFor(() => {
      expect(within(previewList()).getAllByRole("listitem")[1]).toHaveTextContent("docs/feature.md");
    });
  });

  it("shows why a profile cannot be previewed", async () => {
    backend.preview = { kind: "invalidProfile", message: "ticket regex: unclosed group" };
    await renderPage();

    const preview = within(page().getByRole("region", { name: "Preview" }));
    expect(await preview.findByRole("alert")).toHaveTextContent("ticket regex: unclosed group");
  });

  describe("a preview with too much", () => {
    const answer = (files: WorkflowPreviewView_Serialize["artifacts"][number]["files"], isCut: boolean) => {
      backend.preview = () => ({
        root: here.root,
        branch: "m7-workflows",
        ticket: null,
        feature: null,
        artifacts: [{ id: "plans", label: "Plans", kind: "tasks", files, missingVariable: null }],
        isCut,
      });
    };
    const progress = { done: 0, total: 1, blocked: 0, current: null };
    const open = async () => {
      await renderPage();
      const region = within(page().getByRole("region", { name: "Preview" }));
      await region.findByText("Branch m7-workflows");
      return region;
    };

    it("says when files are missing", async () => {
      answer([{ path: "plans/a.md", exists: true, progress: null }], true);
      const preview = await open();

      expect(preview.getByRole("note")).toHaveTextContent(
        "This repository has more files than the app reads at once. Some may be missing here.",
      );
      expect(preview.queryByText(/Could not be read/)).not.toBeInTheDocument();
    });

    it("does not say nothing matches when it was cut", async () => {
      answer([], true);
      const preview = await open();

      expect(preview.getByText("Nothing found in what was read.")).toBeInTheDocument();
      expect(preview.queryByText("No matching files")).not.toBeInTheDocument();
    });

    it("says which task list could not be read", async () => {
      answer([{ path: "plans/a.md", exists: true, progress: null }, { path: "plans/b.md", exists: true, progress }], false);
      const preview = await open();

      expect(preview.getAllByText("Could not be read. It may be too large.")).toHaveLength(1);
      expect(preview.queryByRole("note")).not.toBeInTheDocument();
    });

    it("shows the first part of the files, and more on request", async () => {
      answer(Array.from({ length: 1300 }, (_, n) => ({ path: `plans/${String(n)}.md`, exists: true, progress })), false);
      const preview = await open();
      expect(preview.getAllByText(/^plans\//)).toHaveLength(500);

      fireEvent.click(preview.getByRole("button", { name: "Show more files (800 left)" }));
      expect(preview.getAllByText(/^plans\//)).toHaveLength(1000);
    });
  });

  it("says why the backend refused to save", async () => {
    vi.mocked(api.saveCustomProfile).mockRejectedValueOnce({ kind: "invalidProfile", message: "label is empty" });
    const { user } = await renderPage();

    await user.click(page().getByRole("radio", { name: "Custom" }));
    await user.click(page().getByRole("button", { name: "Save" }));

    const alert = await page().findByRole("alert");
    expect(alert).toHaveTextContent("label is empty");
    expect(banner()).toHaveTextContent("Detected: SDD");
  });

  it("turns Artifacts off and back on", async () => {
    const { user } = await renderPage();

    await user.click(page().getByRole("button", { name: "Turn off" }));
    await settle();
    expect(api.setOff).toHaveBeenCalledWith(PROJECT_ID, true);
    expect(banner()).toHaveTextContent("Off");

    await user.click(page().getByRole("button", { name: "Turn on" }));
    await settle();
    expect(api.setOff).toHaveBeenLastCalledWith(PROJECT_ID, false);
    expect(banner()).toHaveTextContent("Detected: SDD");
  });

  it("exports to the repository only after confirming", async () => {
    const { user } = await renderPage();

    await user.click(page().getByRole("button", { name: "Export to repo" }));
    const confirm = within(await screen.findByRole("dialog", { name: "Export to the repository?" }));
    expect(confirm.getByText(/\.tack\/workflow\.toml/)).toBeInTheDocument();
    await user.click(confirm.getByRole("button", { name: "Cancel" }));
    expect(api.exportToRepo).not.toHaveBeenCalled();

    await user.click(page().getByRole("button", { name: "Export to repo" }));
    await user.click(
      within(await screen.findByRole("dialog", { name: "Export to the repository?" })).getByRole("button", {
        name: "Write file",
      }),
    );
    await settle();

    expect(api.exportToRepo).toHaveBeenCalledWith(PROJECT_ID);
    expect(banner()).toHaveTextContent("From the repository file");
  });

  it("shows a repository file read-only, with its problem and Edit file", async () => {
    backend.setup = {
      ...detectedSetup("sdd"),
      source: "repo",
      preset: null,
      profile: { ...sdd(), name: "Repo SDD" },
      problem: null,
    };
    const { user } = await renderPage();

    expect(banner()).toHaveTextContent("From the repository file");
    expect(page().queryByRole("radiogroup", { name: "Profile" })).not.toBeInTheDocument();
    expect(page().getByRole("textbox", { name: "Name" })).toHaveValue("Repo SDD");
    expect(page().getByRole("textbox", { name: "Name" })).toBeDisabled();
    expect(page().queryByRole("button", { name: "Save" })).not.toBeInTheDocument();

    await user.click(page().getByRole("button", { name: "Edit file" }));
    await settle();

    expect(onEditFile).toHaveBeenCalledWith(REPO_FILE);
  });

  it("says why an invalid repository file cannot be used", async () => {
    backend.setup = {
      ...detectedSetup("sdd"),
      source: "repo",
      preset: null,
      profile: null,
      problem: "unknown key `foo` at line 3",
    };
    await renderPage();

    expect(page().getByRole("alert")).toHaveTextContent("unknown key `foo` at line 3");
    expect(page().getByRole("button", { name: "Edit file" })).toBeInTheDocument();
  });

  it("speaks Spanish", async () => {
    await i18n.changeLanguage("es");
    render(
      <StrictMode>
        <Page />
      </StrictMode>,
    );

    expect(await screen.findByText("Detectado: SDD")).toBeInTheDocument();
    expect(screen.getByRole("button", { name: "Exportar al repositorio" })).toBeInTheDocument();
  });
});
