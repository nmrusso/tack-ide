/**
 * The subagents the demo's coupons session launched (with a short transcript each) and the skills
 * catalog of the sample project. Invented for the demo.
 */
import type {
  AgentRunView_Serialize,
  CatalogDocumentView,
  CatalogItemView_Serialize,
  TranscriptPageView_Serialize,
} from "../../../src/bindings";
import { COUPONS_WT, SHOP_ROOT } from "./project";

const SECOND = 1000;

export function agentsOf(sessionId: string, now: number): AgentRunView_Serialize[] {
  if (sessionId === "s-coupons") {
    const base = { sessionId, parentId: null, hasTranscript: true, activeWorktree: COUPONS_WT } as const;
    return [
      {
        ...base,
        id: "ag-explore",
        agentType: "Explore",
        description: "Explore how checkout reads totals",
        startedAt: now - 190 * SECOND,
        finishedAt: now - 152 * SECOND,
        currentTool: null,
        toolCount: 14,
        lastActivityAt: now - 152 * SECOND,
        lastMessage: "CheckoutPage and the order API both call computeTotals; nothing else reads the cart.",
        status: { state: "done" },
      },
      {
        ...base,
        id: "ag-tests",
        agentType: "general-purpose",
        description: "Write coupon tests",
        startedAt: now - 75 * SECOND,
        finishedAt: null,
        currentTool: { name: "Bash", summary: "pnpm vitest run src/cart", since: now - 4 * SECOND },
        toolCount: 9,
        lastActivityAt: now - 4 * SECOND,
        lastMessage: "Adding the minimum-subtotal case.",
        status: { state: "running" },
      },
      {
        ...base,
        id: "ag-contract",
        agentType: "code-reviewer",
        description: "Check totals against the API contract",
        startedAt: now - 70 * SECOND,
        finishedAt: null,
        currentTool: { name: "Read", summary: "docs/api/orders.md", since: now - 11 * SECOND },
        toolCount: 6,
        lastActivityAt: now - 11 * SECOND,
        lastMessage: "The order API expects `discount` in cents as well.",
        status: { state: "running" },
      },
    ];
  }
  if (sessionId === "s-ratelimit") {
    return [
      {
        id: "ag-bench",
        sessionId,
        parentId: null,
        agentType: "general-purpose",
        description: "Benchmark the limiter under load",
        startedAt: now - 400 * SECOND,
        finishedAt: null,
        currentTool: { name: "Bash", summary: "pnpm bench rate-limit", since: now - 380 * SECOND },
        toolCount: 3,
        lastActivityAt: now - 380 * SECOND,
        lastMessage: null,
        hasTranscript: true,
        status: { state: "stalled", tool: { name: "Bash", summary: "pnpm bench rate-limit" }, since: now - 380 * SECOND },
        activeWorktree: null,
      },
    ];
  }
  return [];
}

export function transcriptOf(agentId: string): TranscriptPageView_Serialize {
  if (agentId !== "ag-tests") return { fromLine: 0, nextLine: 0, entries: [] };
  return {
    fromLine: 0,
    nextLine: 7,
    entries: [
      { kind: "userText", line: 0, text: "Write unit tests for src/cart/coupons.ts: percent, fixed, cap at subtotal, minimum subtotal, code normalization." },
      { kind: "toolUse", line: 1, toolUseId: "tu-1", name: "Read", summary: "src/cart/coupons.ts" },
      { kind: "toolResult", line: 2, toolUseId: "tu-1", text: "31 lines", isError: false, truncated: false },
      { kind: "toolUse", line: 3, toolUseId: "tu-2", name: "Write", summary: "src/cart/coupons.test.ts" },
      { kind: "toolResult", line: 4, toolUseId: "tu-2", text: "Wrote 24 lines", isError: false, truncated: false },
      { kind: "assistantText", line: 5, text: "Four cases pass. Adding the minimum-subtotal case." },
      { kind: "toolUse", line: 6, toolUseId: "tu-3", name: "Bash", summary: "pnpm vitest run src/cart" },
    ],
  };
}

function skill(name: string, description: string, source: CatalogItemView_Serialize["source"], dir: string): CatalogItemView_Serialize {
  return {
    kind: "skill",
    name,
    qualifiedName: name,
    description,
    source,
    path: `${dir}/${name}/SKILL.md`,
    frontmatter: [
      { key: "name", value: name },
      { key: "description", value: description },
    ],
    invocation: `/${name}`,
    shadowedBy: null,
  };
}

export function catalogItems(root: string | null): CatalogItemView_Serialize[] {
  const project = `${root ?? SHOP_ROOT}/.claude/skills`;
  const user = "/home/dev/.claude/skills";
  return [
    skill("plan-feature", "Turn a ticket into PLAN.md, feature.md and tests.md before coding.", { kind: "project" }, project),
    skill("checkout-rules", "Pricing rules of the shop: cents everywhere, coupons before tax.", { kind: "project" }, project),
    skill("release-notes", "Draft release notes from merged pull requests.", { kind: "project" }, project),
    skill("tdd", "Write the failing test first, then the smallest change that passes.", { kind: "user" }, user),
    skill("commit-message", "Conventional commit messages from the staged diff.", { kind: "user" }, user),
    {
      kind: "agent",
      name: "code-reviewer",
      qualifiedName: "code-reviewer",
      description: "Reviews a diff for bugs and broken conventions.",
      source: { kind: "project" },
      path: `${root ?? SHOP_ROOT}/.claude/agents/code-reviewer.md`,
      frontmatter: [{ key: "name", value: "code-reviewer" }],
      invocation: null,
      shadowedBy: null,
    },
  ];
}

export function catalogDocument(path: string): CatalogDocumentView {
  const name = path.split("/").at(-2) ?? "skill";
  return {
    path,
    frontmatter: [{ key: "name", value: name }],
    body: `# ${name}\n\nUse this skill when the task matches its description.\n\n1. Read the relevant files first.\n2. Keep prices in integer cents.\n3. Add a test for every rule.\n`,
  };
}
