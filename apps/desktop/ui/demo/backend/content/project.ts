/**
 * The demo's sample project: "acme-shop", an invented TypeScript web shop, with two linked worktrees
 * its agents work in, and a second small project ("acme-api"). Everything here is made up for the
 * demo; paths use a generic `/home/dev` home.
 */
import type { ProjectView, ProjectWorktreeView_Serialize } from "../../../src/bindings";

export const HOME = "/home/dev";
export const SHOP_ROOT = `${HOME}/projects/acme-shop`;
export const API_ROOT = `${HOME}/projects/acme-api`;
export const COUPONS_WT = `${SHOP_ROOT}/.worktrees/checkout-coupons`;
export const ROUNDING_WT = `${SHOP_ROOT}/.worktrees/fix-cart-rounding`;

export const SHOP: ProjectView = {
  id: "p-acme-shop",
  name: "acme-shop",
  root: SHOP_ROOT,
  worktreeMode: "ask",
  worktreeNameTemplate: "{session}",
  trusted: true,
};

export const API: ProjectView = {
  id: "p-acme-api",
  name: "acme-api",
  root: API_ROOT,
  worktreeMode: "off",
  worktreeNameTemplate: "{session}",
  trusted: true,
};

export const SHOP_WORKTREES: ProjectWorktreeView_Serialize[] = [
  { path: SHOP_ROOT, branch: "main", head: "4f2c9a1", isMain: true, locked: false, prunable: false },
  { path: COUPONS_WT, branch: "feat/checkout-coupons", head: "b81e0d7", isMain: false, locked: false, prunable: false },
  { path: ROUNDING_WT, branch: "fix/cart-rounding", head: "9ad3f52", isMain: false, locked: false, prunable: false },
];

export const API_WORKTREES: ProjectWorktreeView_Serialize[] = [
  { path: API_ROOT, branch: "main", head: "1c7be40", isMain: true, locked: false, prunable: false },
];

/** Worktrees made in this run (a new session in its own worktree), by path: their branch. */
const madeWorktrees = new Map<string, string>();

/** Records a worktree a new session created (`<root>/.claude/worktrees/<name>` on branch `<name>`). */
export function addShopWorktree(path: string, branch: string): void {
  madeWorktrees.set(path, branch);
  SHOP_WORKTREES.push({ path, branch, head: "4f2c9a1", isMain: false, locked: false, prunable: false });
}

/** The branch checked out at a folder of either project. */
export function branchAt(root: string): string {
  for (const [path, branch] of madeWorktrees) if (root === path || root.startsWith(`${path}/`)) return branch;
  if (root.startsWith(COUPONS_WT)) return "feat/checkout-coupons";
  if (root.startsWith(ROUNDING_WT)) return "fix/cart-rounding";
  return "main";
}

/** The worktree root a folder belongs to (the deepest one that contains it). */
export function worktreeOf(path: string): string {
  for (const root of [...madeWorktrees.keys(), COUPONS_WT, ROUNDING_WT, API_ROOT, SHOP_ROOT]) {
    if (path === root || path.startsWith(`${root}/`)) return root;
  }
  return path;
}
