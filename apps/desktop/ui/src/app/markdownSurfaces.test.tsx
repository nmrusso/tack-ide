import { resetAppBackend } from "@/app/testing/appBackend";
import { act, render, screen } from "@testing-library/react";
import { StrictMode, type ReactNode } from "react";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { agentRun, SubagentView, transcriptPage } from "@/features/agents/testing";
import { CatalogItemDetail, useCatalogStore } from "@/features/catalog/testing";
import { emitFilesChanged, MarkdownViewer, textFile, useFilesEvents } from "@/features/files/testing";
import { pendingRequest, PlanReview } from "@/features/inbox/testing";
import { alpha, workContext } from "@/features/projects/testing";
import { ArtifactsPanel, PlansIndexDialog } from "@/features/workflows";
import {
  FEATURE_PATH,
  installFakeBackend,
  PLAN_PATH,
  progressOf,
  sddBackend,
  task,
  useArtifactsStore,
  usePlansIndexStore,
} from "@/features/workflows/testing";
import { settle } from "@/shared/testing/settle";

/**
 * Every place that shows Markdown from a repository or an agent, next to a sibling under the same
 * root: a text too costly to format, and one that cannot be drawn at all, arrive while it shows.
 */

/** The real parser, broken for a text that says so (what no limit foresaw). */
vi.mock("react-markdown", async (importOriginal) => {
  const actual = await importOriginal<typeof import("react-markdown")>();
  return {
    ...actual,
    default: (props: Parameters<typeof actual.default>[0]) => {
      if (props.children?.includes("UNRENDERABLE")) throw new RangeError("Maximum call stack size exceeded");
      return actual.default(props);
    },
  };
});

const agentsApi = await vi.importMock<typeof import("@/features/agents/adapters/agentsApi")>("@/features/agents/adapters/agentsApi");
const filesApi = await vi.importMock<typeof import("@/features/files/adapters/filesApi")>("@/features/files/adapters/filesApi");
const workflowsApi = await vi.importMock<typeof import("@/features/workflows/adapters/workflowsApi")>("@/features/workflows/adapters/workflowsApi");

/** A place with a text in it: `write` changes the text while the place shows. */
interface Place {
  node: (text: string) => ReactNode;
  write: (text: string, rerender: (node: ReactNode) => void) => void | Promise<void>;
}

const FILE = "/work/alpha/README.md";
const noop = () => undefined;
const context = workContext({ projectId: alpha.id, cwd: alpha.root });

/** The Artifacts tab's backend: `text` as a task's label, or as a document's text. */
function artifacts(place: "task" | "document"): Place {
  const backend = sddBackend();
  const put = (text: string) => {
    if (place === "document") backend.documents[FEATURE_PATH] = text;
    else {
      const tasks = [task(text, "pending", 0, 3)];
      for (const [path, list] of Object.entries(backend.taskLists)) backend.taskLists[path] = { ...list, tasks, progress: progressOf(tasks) };
    }
  };
  return {
    node: (text) => {
      put(text);
      installFakeBackend(workflowsApi, backend);
      return <ArtifactsPanel context={context} />;
    },
    write: async (text) => {
      put(text);
      if (place === "document" && useArtifactsStore.getState().openDocument === null) {
        await act(() => useArtifactsStore.getState().toggleDocument(FEATURE_PATH));
      }
      act(() => {
        backend.emitChanged({ root: alpha.root, paths: [place === "document" ? FEATURE_PATH : PLAN_PATH] });
      });
    },
  };
}

/** The opened file, following its changes on disk as the app does. */
function OpenedFile() {
  useFilesEvents(alpha.root);
  return <MarkdownViewer root={alpha.root} path={FILE} />;
}

function plansIndex(text: string) {
  const progress = progressOf([task(text, "inProgress")]);
  usePlansIndexStore.setState({
    isOpen: true,
    root: alpha.root,
    status: "ready",
    plans: [{ ticket: "T-1", label: "Plan", path: PLAN_PATH, worktreePath: alpha.root, branch: "main", isMainWorktree: true, owned: true, progress } as never],
  });
}

function catalogItem(text: string) {
  useCatalogStore.setState({
    openItem: { path: "/work/alpha/.claude/skills/a/SKILL.md", status: "ready", document: { frontmatter: [], body: text } as never, error: null },
  });
}

const PLACES: Record<string, () => Place> = {
  "an opened Markdown file": () => {
    const serve = (text: string, hash: string) => {
      vi.mocked(filesApi.readFile).mockResolvedValue(textFile(text, hash));
    };
    return {
      node: (text) => {
        serve(text, "h1");
        return <OpenedFile />;
      },
      write: (text) => {
        serve(text, text);
        emitFilesChanged({ root: alpha.root, paths: [FILE] });
      },
    };
  },
  "a task in the Artifacts tab": () => artifacts("task"),
  "a document in the Artifacts tab": () => artifacts("document"),
  "a plan's current task in the plans index": () => ({
    node: (text) => {
      plansIndex(text);
      return <PlansIndexDialog />;
    },
    write: (text) => {
      act(() => {
        plansIndex(text);
      });
    },
  }),
  "a skill's file": () => ({
    node: (text) => {
      catalogItem(text);
      return <CatalogItemDetail root={alpha.root} sessionId={null} />;
    },
    write: (text) => {
      act(() => {
        catalogItem(text);
      });
    },
  }),
  "a subagent's message": () => {
    let line = 1;
    let push: Parameters<typeof agentsApi.watchAgentTranscript>[3] = noop;
    return {
      node: (text) => {
        vi.mocked(agentsApi.readAgentTranscript).mockResolvedValue(transcriptPage([{ kind: "assistantText", line, text }]));
        vi.mocked(agentsApi.watchAgentTranscript).mockImplementation((_session, _agent, _from, onPage) => {
          push = onPage;
          return Promise.resolve();
        });
        return <SubagentView run={agentRun({ id: "a-1", agentType: "Explore" })} root={alpha.root} onOpenFile={noop} onClose={noop} />;
      },
      write: (text) => {
        line += 1;
        act(() => {
          push(transcriptPage([{ kind: "assistantText", line, text }]));
        });
      },
    };
  },
  "a plan in the inbox": () => {
    const node = (text: string) => (
      <PlanReview request={pendingRequest({ id: "r-1" })} plan={text} planFilePath={null} disabled={false} onSendBack={noop} onGoTo={noop} />
    );
    return {
      node,
      write: (text, rerender) => {
        rerender(node(text));
      },
    };
  },
};

const NESTED = `${">".repeat(12_000)}x`;
const shown = (text: string) => document.body.textContent.includes(text);

beforeEach(() => {
  resetAppBackend();
  vi.spyOn(console, "error").mockImplementation(() => undefined);
});

describe.each(Object.entries(PLACES))("%s", (_name, placeOf) => {
  it.each([
    ["too costly to format", NESTED],
    ["that cannot be drawn", "UNRENDERABLE text"],
  ])("shows a text %s as plain text, keeps the rest of the window, and formats the next one", async (_why, bad) => {
    const place = placeOf();
    const inWindow = (node: ReactNode) => (
      <StrictMode>
        <aside>terminals</aside>
        {node}
      </StrictMode>
    );
    const view = render(inWindow(place.node("Fine **first**")));
    const write = async (text: string) => {
      await place.write(text, (node) => {
        view.rerender(inWindow(node));
      });
      await settle();
    };
    await settle();
    await write("Fine **second**");
    expect(screen.getByText("second").tagName).toBe("STRONG");
    const sibling = screen.getByText("terminals");

    await write(bad);
    expect(shown(bad)).toBe(true);
    expect(shown("plain text")).toBe(true);
    expect(screen.getByText("terminals")).toBe(sibling);

    await write("Fixed **third**");
    expect(screen.getByText("third").tagName).toBe("STRONG");
    expect(screen.getByText("terminals")).toBe(sibling);
  });
});
