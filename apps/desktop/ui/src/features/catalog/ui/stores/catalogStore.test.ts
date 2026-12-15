import { beforeEach, describe, expect, it, vi } from "vitest";
import * as api from "@/features/catalog/adapters/catalogApi";
import {
  catalogBackend,
  installFakeCatalog,
  item,
  ROOT,
  USER_REVIEW,
  type FakeCatalogBackend,
} from "@/features/catalog/adapters/catalogApi.fake";
import type { CatalogItem } from "@/features/catalog/domain/types";
import { announceSessionClosed } from "@/shared/lib/sessionClosed";
import { catalogOf, useCatalogStore } from "./catalogStore";

vi.mock("@/features/catalog/adapters/catalogApi", async (importOriginal) =>
  (await import("@/features/catalog/adapters/catalogApi.fake")).mockCatalogApi(importOriginal),
);

let backend: FakeCatalogBackend;
const store = () => useCatalogStore.getState();

function deferred<T>() {
  let resolve!: (value: T) => void;
  const promise = new Promise<T>((r) => {
    resolve = r;
  });
  return { promise, resolve };
}

beforeEach(() => {
  backend = catalogBackend();
  installFakeCatalog(api, backend);
});

describe("catalog store", () => {
  it("lists a root's catalog, and the user's alone without a root", async () => {
    await store().load(ROOT);
    await store().load(null);

    expect(catalogOf(store(), ROOT).status).toBe("ready");
    expect(catalogOf(store(), ROOT).items).toHaveLength(9);
    expect(catalogOf(store(), null).items.some((i) => i.source.kind === "project")).toBe(false);
    expect(api.listCatalog).toHaveBeenCalledWith(null);
  });

  it("keeps what it showed while it reads again, and only the latest answer wins", async () => {
    await store().load(ROOT);
    const slow = deferred<CatalogItem[]>();
    vi.mocked(api.listCatalog).mockImplementationOnce(() => slow.promise);
    const first = store().load(ROOT);
    expect(catalogOf(store(), ROOT).items).toHaveLength(9);

    backend.catalogs[ROOT] = [item({ name: "fresh", path: `${ROOT}/.claude/skills/fresh/SKILL.md` })];
    await store().load(ROOT);
    slow.resolve([]);
    await first;

    expect(catalogOf(store(), ROOT).items.map((i) => i.name)).toEqual(["fresh"]);
  });

  it("shows a failed listing as an error kind", async () => {
    backend.catalogs[ROOT] = { kind: "unknownRoot", message: "not open" };
    await store().load(ROOT);
    expect(catalogOf(store(), ROOT)).toMatchObject({ status: "error", error: { kind: "unknownRoot" } });
  });

  it("refetches the root a change names, and every catalog when the user's changed", async () => {
    await store().load(ROOT);
    await store().load(null);
    vi.mocked(api.listCatalog).mockClear();

    store().handleChanged({ root: "/elsewhere" });
    expect(api.listCatalog).not.toHaveBeenCalled();
    store().handleChanged({ root: ROOT });
    expect(api.listCatalog).toHaveBeenCalledTimes(1);
    store().handleChanged({ root: null });
    expect(api.listCatalog).toHaveBeenCalledTimes(3);
  });

  it("follows a root (watch) and stops following it", async () => {
    await store().follow(ROOT);
    expect(backend.watched).toEqual([ROOT]);
    expect(catalogOf(store(), ROOT).status).toBe("ready");
    store().unfollow(ROOT);
    await Promise.resolve();
    expect(backend.watched).toEqual([]);
  });

  it("says when the folders cannot be followed", async () => {
    vi.mocked(api.watchCatalog).mockRejectedValueOnce({ kind: "watch", message: "inotify" });
    await store().follow(ROOT);
    expect(store().watchFailed).toBe(true);
  });

  it("reads an item's file and reads it again when the catalog changes", async () => {
    await store().load(ROOT);
    await store().showItem(USER_REVIEW);
    expect(store().openItem).toMatchObject({ path: USER_REVIEW, status: "ready" });
    expect(store().openItem?.document?.body).toContain("Check **every** changed file.");

    backend.bodies[USER_REVIEW] = "# Review v2\n";
    store().handleChanged({ root: null });
    await vi.waitFor(() => {
      expect(store().openItem?.document?.body).toBe("# Review v2\n");
    });

    store().hideItem();
    expect(store().openItem).toBeNull();
  });

  it("says when an open item is gone", async () => {
    await store().load(ROOT);
    await store().showItem(USER_REVIEW);
    backend.catalogs = { [ROOT]: [], "": [] };
    store().handleChanged({ root: null });
    await vi.waitFor(() => {
      expect(store().openItem).toMatchObject({ status: "error", error: { kind: "notListed" } });
    });
  });
});

describe("closed sessions", () => {
  const WORKTREE = `${ROOT}/.claude/worktrees/x`;

  it("forgets the roots only a closed session listed; shared roots and the user's stay", async () => {
    await store().load(ROOT, "s-1");
    await store().load(ROOT, "s-2");
    await store().load(WORKTREE, "s-1");
    await store().load(null, "s-1");

    announceSessionClosed("s-1");

    expect(Object.keys(store().entries).sort()).toEqual(["", ROOT].sort());
  });

  it("keeps a root shown when its session closes until the panel stops following it", async () => {
    await store().follow(WORKTREE, "s-1");

    announceSessionClosed("s-1");
    expect(catalogOf(store(), WORKTREE).status).toBe("ready");

    store().unfollow(WORKTREE);
    expect(store().entries[WORKTREE]).toBeUndefined();
  });

  it("a root followed without a session stays after the panel leaves it", async () => {
    await store().follow(ROOT, null);
    store().unfollow(ROOT);

    expect(catalogOf(store(), ROOT).status).toBe("ready");
  });

  it("a listing still running when its session closes leaves nothing behind", async () => {
    const slow = deferred<CatalogItem[]>();
    vi.mocked(api.listCatalog).mockImplementationOnce(() => slow.promise);
    const loading = store().load(WORKTREE, "s-1");

    announceSessionClosed("s-1");
    slow.resolve([]);
    await loading;

    expect(store().entries[WORKTREE]).toBeUndefined();
  });
});
