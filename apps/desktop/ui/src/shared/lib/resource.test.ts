import { beforeEach, describe, expect, it, vi } from "vitest";
import { flushPromises } from "@/shared/testing/settle";
import { createKeyedLoader, holdKey, releaseHolder, type Holders, type LoadState } from "./resource";

function deferred<T>() {
  let resolve!: (value: T) => void;
  let reject!: (error: unknown) => void;
  const promise = new Promise<T>((ok, fail) => {
    resolve = ok;
    reject = fail;
  });
  return { promise, resolve, reject };
}

/** A store as small as it gets: load states and answers by key. */
let states: Record<string, LoadState>;
let values: Record<string, string>;
let answers: Map<string, ReturnType<typeof deferred<string>>[]>;
const fetch = vi.fn((arg: { id: string }) => {
  const answer = deferred<string>();
  answers.set(arg.id, [...(answers.get(arg.id) ?? []), answer]);
  return answer.promise;
});

function makeLoader() {
  return createKeyedLoader<{ id: string }, string>({
    key: (arg) => arg.id,
    fetch,
    stateOf: (key) => states[key],
    onStart: (key) => {
      states[key] = "loading";
    },
    onLoad: (key, value) => {
      states[key] = "loaded";
      values[key] = value;
    },
    onFail: (key) => {
      states[key] = "failed";
    },
  });
}

const answer = (id: string, index: number) => {
  const found = answers.get(id)?.[index];
  if (!found) throw new Error(`no read #${String(index)} of ${id}`);
  return found;
};

beforeEach(() => {
  states = {};
  values = {};
  answers = new Map();
  fetch.mockClear();
});

describe("createKeyedLoader", () => {
  it("in turn: never two reads of a key at once, and one more for all who asked meanwhile", async () => {
    const loader = makeLoader();
    const first = loader.loadInTurn({ id: "a" });
    const more = [loader.loadInTurn({ id: "a" }), loader.loadInTurn({ id: "a" })];
    void loader.loadInTurn({ id: "b" });
    expect(fetch.mock.calls.map(([arg]) => arg.id)).toEqual(["a", "b"]);

    answer("a", 0).resolve("old");
    await first;
    await flushPromises();
    expect(values.a).toBe("old");
    expect(fetch).toHaveBeenCalledTimes(3);

    answer("a", 1).resolve("new");
    await Promise.all(more);
    expect(values.a).toBe("new");
    expect(fetch).toHaveBeenCalledTimes(3);
  });

  it("in turn: what is due follows a failed read too, but not one of a key forgotten meanwhile", async () => {
    const loader = makeLoader();
    void loader.loadInTurn({ id: "a" });
    void loader.loadInTurn({ id: "a" });
    answer("a", 0).reject(new Error("gone"));
    await flushPromises();
    expect(fetch).toHaveBeenCalledTimes(2);

    void loader.loadInTurn({ id: "a" });
    loader.forget("a");
    answer("a", 1).resolve("late");
    await flushPromises();
    expect(fetch).toHaveBeenCalledTimes(2);
  });

  it("reports loading, then loaded with the answer", async () => {
    const loader = makeLoader();
    const loading = loader.load({ id: "a" });
    expect(states.a).toBe("loading");

    answer("a", 0).resolve("A");
    await loading;

    expect(states.a).toBe("loaded");
    expect(values.a).toBe("A");
  });

  it("reports failed when the read fails", async () => {
    const loader = makeLoader();
    const loading = loader.load({ id: "a" });
    answer("a", 0).reject(new Error("down"));
    await loading;

    expect(states.a).toBe("failed");
    expect(values.a).toBeUndefined();
  });

  it("keeps only the latest answer of a key, whichever arrives first", async () => {
    const loader = makeLoader();
    const first = loader.load({ id: "a" });
    const second = loader.load({ id: "a" });

    answer("a", 1).resolve("new");
    await second;
    answer("a", 0).resolve("old");
    await first;

    expect(values.a).toBe("new");
    expect(fetch).toHaveBeenCalledTimes(2);
  });

  it("drops an older read's failure once a newer one answered", async () => {
    const loader = makeLoader();
    const first = loader.load({ id: "a" });
    const second = loader.load({ id: "a" });
    answer("a", 1).resolve("new");
    await second;
    answer("a", 0).reject(new Error("late"));
    await first;

    expect(states.a).toBe("loaded");
  });

  it("keys are independent", async () => {
    const loader = makeLoader();
    const a = loader.load({ id: "a" });
    const b = loader.load({ id: "b" });
    answer("b", 0).resolve("B");
    answer("a", 0).resolve("A");
    await Promise.all([a, b]);

    expect(values).toEqual({ a: "A", b: "B" });
  });

  it("ensure joins the read in flight instead of starting another", async () => {
    const loader = makeLoader();
    const first = loader.ensure({ id: "a" });
    const second = loader.ensure({ id: "a" });
    expect(fetch).toHaveBeenCalledTimes(1);

    answer("a", 0).resolve("A");
    await Promise.all([first, second]);
    await loader.ensure({ id: "a" });

    expect(fetch).toHaveBeenCalledTimes(1);
    expect(values.a).toBe("A");
  });

  it("ensure does not read again a key that failed (a retry is an explicit load)", async () => {
    const loader = makeLoader();
    const first = loader.ensure({ id: "a" });
    answer("a", 0).reject(new Error("down"));
    await first;
    await loader.ensure({ id: "a" });

    expect(fetch).toHaveBeenCalledTimes(1);
  });

  it("refresh reads again only a key that was asked for", async () => {
    const loader = makeLoader();
    await loader.refresh({ id: "a" });
    expect(fetch).not.toHaveBeenCalled();

    const first = loader.load({ id: "a" });
    answer("a", 0).resolve("A");
    await first;
    const again = loader.refresh({ id: "a" });
    answer("a", 1).resolve("A2");
    await again;

    expect(values.a).toBe("A2");
  });

  it("forget drops the answer of a read in flight, and the next ensure reads again", async () => {
    const loader = makeLoader();
    const first = loader.ensure({ id: "a" });
    loader.forget("a");
    delete states.a;

    const second = loader.ensure({ id: "a" });
    expect(fetch).toHaveBeenCalledTimes(2);
    answer("a", 0).resolve("stale");
    await first;
    expect(values.a).toBeUndefined();

    answer("a", 1).resolve("fresh");
    await second;
    expect(values.a).toBe("fresh");
  });

  it("drops an answer for a key the store no longer has (its state was reset)", async () => {
    const loader = makeLoader();
    const loading = loader.load({ id: "a" });
    states = {};
    answer("a", 0).resolve("A");
    await loading;
    await flushPromises();

    expect(values.a).toBeUndefined();
    expect(states.a).toBeUndefined();
  });
});

describe("holders", () => {
  it("holdKey adds a holder once and keeps the record when nothing changes", () => {
    const one = holdKey({}, "k", "s-1");
    expect(one).toEqual({ k: ["s-1"] });
    expect(holdKey(one, "k", "s-1")).toBe(one);
    expect(holdKey(one, "k", "s-2")).toEqual({ k: ["s-1", "s-2"] });
  });

  it("releaseHolder frees the keys nobody else holds", () => {
    const holders: Holders = { a: ["s-1"], b: ["s-1", "s-2"], c: ["s-2"] };
    const { holders: kept, freed } = releaseHolder(holders, "s-1");

    expect(freed).toEqual(["a"]);
    expect(kept).toEqual({ b: ["s-2"], c: ["s-2"] });
  });

  it("releaseHolder keeps the record when the holder held nothing", () => {
    const holders: Holders = { a: ["s-1"] };
    const released = releaseHolder(holders, "s-9");

    expect(released.freed).toEqual([]);
    expect(released.holders).toBe(holders);
  });
});
