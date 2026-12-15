/**
 * The sample project's workflow artifacts (a spec-driven plan for ticket ABC-123 in the coupons
 * worktree): the Artifacts tab, the plans index and the `3/7` badge read these. Invented for the demo.
 */
import type {
  ArtifactView_Serialize,
  PlanView_Serialize,
  TaskListFile,
  TaskListView_Serialize,
  TaskView,
  TicketView_Serialize,
} from "../../../src/bindings";
import type { Handlers } from "../ipc";
import { branchAt, COUPONS_WT, ROUNDING_WT, SHOP, SHOP_ROOT, worktreeOf } from "./project";

const DIR = ".changelog/ABC-123";

const PLAN = `# ABC-123 — Coupons at checkout

Customers can enter one coupon code at checkout: a percentage off or a fixed amount.

## Tasks

- [x] **T1** Coupon model: \`percent\` and \`fixed\`, with an optional minimum subtotal
- [x] **T2** \`computeTotals\` applies the coupon before shipping and tax
- [x] **T3** Show the discount line in \`CheckoutSummary\`
- [ ] **T4** Unit tests for every coupon rule
- [ ] **T5** Validate codes on the order API (\`POST /orders\`)
- [ ] **T6** Coupon field with inline errors on the checkout page
- [ ] **T7** Update \`docs/api/orders.md\`

## Decisions

| Question | Decision |
| --- | --- |
| Free shipping threshold | On the subtotal **after** the coupon |
| Discount larger than the subtotal | Capped at the subtotal |
| Several coupons | Not in this ticket |
`;

const FEATURE = `# Feature: coupons at checkout

\`\`\`gherkin
Scenario: A percentage coupon
  Given a cart with a subtotal of $80.00
  When the customer applies SPRING10
  Then the discount is $8.00 and tax is computed on $72.00

Scenario: A coupon below its minimum
  Given a cart with a subtotal of $60.00
  When the customer applies BIG20 (minimum $100.00)
  Then the coupon is rejected with "Spend $100.00 to use this code"
\`\`\`
`;

const TESTS = `# Tests

- \`coupons.test.ts\` — percent, fixed, cap, minimum, normalization
- \`totals.test.ts\` — shipping and tax after the discount
- \`checkout.e2e.ts\` — apply, remove and reject a code
`;

const TASKS: TaskView[] = [
  { text: "**T1** Coupon model: `percent` and `fixed`, with an optional minimum subtotal", state: "done", depth: 0, line: 7 },
  { text: "**T2** `computeTotals` applies the coupon before shipping and tax", state: "done", depth: 0, line: 8 },
  { text: "**T3** Show the discount line in `CheckoutSummary`", state: "done", depth: 0, line: 9 },
  { text: "**T4** Unit tests for every coupon rule", state: "inProgress", depth: 0, line: 10 },
  { text: "**T5** Validate codes on the order API (`POST /orders`)", state: "pending", depth: 0, line: 11 },
  { text: "**T6** Coupon field with inline errors on the checkout page", state: "pending", depth: 0, line: 12 },
  { text: "**T7** Update `docs/api/orders.md`", state: "pending", depth: 0, line: 13 },
];

const progress = { done: 3, total: 7, blocked: 0, current: "**T4** Unit tests for every coupon rule" };

const DOCS: Record<string, string> = {
  [`${DIR}/PLAN.md`]: PLAN,
  [`${DIR}/feature.md`]: FEATURE,
  [`${DIR}/tests.md`]: TESTS,
};

const PLANS: PlanView_Serialize[] = [
  { artifactId: "plan", label: "ABC-123 — Coupons at checkout", path: `${DIR}/PLAN.md`, worktreePath: COUPONS_WT, branch: "feat/checkout-coupons", isMainWorktree: false, owned: true, ticket: "ABC-123", progress },
  { artifactId: "plan", label: "ABC-131 — Cart rounding", path: ".changelog/ABC-131/PLAN.md", worktreePath: ROUNDING_WT, branch: "fix/cart-rounding", isMainWorktree: false, owned: true, ticket: "ABC-131", progress: { done: 2, total: 3, blocked: 0, current: "**T3** Regression test for long carts" } },
  { artifactId: "plan", label: "ABC-118 — Product page accessibility", path: ".changelog/ABC-118/PLAN.md", worktreePath: SHOP_ROOT, branch: "main", isMainWorktree: true, owned: false, ticket: "ABC-118", progress: { done: 5, total: 5, blocked: 0, current: null } },
];

const hasPlan = (root: string) => worktreeOf(root) === COUPONS_WT;

function ticketAt(root: string): TicketView_Serialize | null {
  return hasPlan(root) ? { id: "ABC-123", url: "https://tracker.example.com/ABC-123" } : null;
}

/** The profile's artifacts at a folder: the coupons worktree has its ticket's, the others none yet. */
function artifactsAt(root: string): ArtifactView_Serialize[] {
  if (!hasPlan(root)) {
    return [{ id: "plan", label: "Plan", kind: "tasks", files: [{ path: ".changelog/{ticket}/PLAN.md", exists: false, progress: null }], missingVariable: "ticket" }];
  }
  return [
    { id: "plan", label: "Plan", kind: "tasks", files: [{ path: `${DIR}/PLAN.md`, exists: true, progress }], missingVariable: null },
    { id: "feature", label: "Feature", kind: "doc", files: [{ path: `${DIR}/feature.md`, exists: true, progress: null }], missingVariable: null },
    { id: "tests", label: "Tests", kind: "doc", files: [{ path: `${DIR}/tests.md`, exists: true, progress: null }], missingVariable: null },
  ];
}

/** A task list of a folder; a file that is not its plan has no tasks. */
function taskListAt(root: string, { artifactId, path }: TaskListFile): TaskListView_Serialize {
  return hasPlan(root) && path === `${DIR}/PLAN.md`
    ? { artifactId, path, exists: true, progress, tasks: TASKS, isCut: false }
    : { artifactId, path, exists: false, progress: { done: 0, total: 0, blocked: 0, current: null }, tasks: [], isCut: false };
}

export function workflowHandlers() {
  const profile = { name: "sdd", version: 1 };
  return {
    resolveSessionWorkflow: (query) => ({
      root: query.root,
      branch: query.branch ?? null,
      profile,
      ticket: ticketAt(query.root),
      source: "repo",
      preset: "sdd",
      feature: null,
      ticketCandidates: [],
    }),
    listArtifacts: (query) => ({ artifacts: artifactsAt(query.root), isCut: false }),
    readPlanProgress: (query) => (hasPlan(query.root) ? progress : null),
    readTaskLists: (query) => ({ lists: query.files.map((file) => taskListAt(query.root, file)), isCut: false }),
    readArtifactDocument: (query) => ({ path: query.path, content: DOCS[query.path.replace(`${query.root}/`, "")] ?? DOCS[query.path] ?? "" }),
    listPlansAcrossWorktrees: () => ({ plans: PLANS, isCut: false }),
    watchArtifacts: () => null,
    unwatchArtifacts: () => null,
    listWorkflowFeatures: () => ({ dir: ".changelog", features: [{ name: "ABC-123", modifiedMs: Date.now() }], current: hasPlan(COUPONS_WT) ? "ABC-123" : null, branchFeature: null }),
    getWorkflowSetup: () => ({ projectId: SHOP.id, source: "repo", preset: "sdd", profile: null, detected: "sdd", repoFile: `${SHOP_ROOT}/.tack/workflow.toml`, problem: null, presets: [] }),
    previewWorkflow: (query) => {
      const root = query.root ?? SHOP_ROOT;
      return {
        root,
        branch: query.branch ?? branchAt(root),
        ticket: ticketAt(root),
        feature: null,
        artifacts: artifactsAt(root),
        isCut: false,
      };
    },
  } satisfies Handlers;
}
