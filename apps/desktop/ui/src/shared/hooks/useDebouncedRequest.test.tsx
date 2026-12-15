import { act, screen } from "@testing-library/react";
import { useState } from "react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { renderApp } from "@/shared/testing/renderApp";
import { settle } from "@/shared/testing/settle";
import { useDebouncedRequest } from "./useDebouncedRequest";

/** A read the test answers by hand. */
interface Pending {
  query: string;
  resolve: (value: string) => void;
  reject: (error: unknown) => void;
}

const DELAY = 250;

function setup(initial: string | null) {
  const pending: Pending[] = [];
  const fetch = vi.fn((query: string) => {
    return new Promise<string>((resolve, reject) => {
      pending.push({ query, resolve, reject });
    });
  });
  let setQuery: (query: string | null) => void = () => undefined;
  function Search() {
    const [query, set] = useState(initial);
    setQuery = set;
    // A new closure every render: the hook reads the latest one when its timer fires.
    const result = useDebouncedRequest(query, () => fetch(query ?? ""), DELAY);
    const error = result.status === "error" ? String(result.error) : "none";
    return <p data-testid="state">{`${result.status} ${result.data ?? "-"} ${error}`}</p>;
  }
  return {
    pending,
    fetch,
    rendered: renderApp(Search),
    type: (query: string | null) => {
      act(() => {
        setQuery(query);
      });
    },
  };
}

const state = () => screen.getByTestId("state").textContent;

async function elapse(ms: number) {
  act(() => {
    vi.advanceTimersByTime(ms);
  });
  await settle();
}

describe("useDebouncedRequest", () => {
  beforeEach(() => {
    vi.useFakeTimers();
  });
  afterEach(() => {
    vi.useRealTimers();
  });

  it("is idle without a key and asks nothing", async () => {
    const { fetch, rendered } = setup(null);
    await rendered;
    await elapse(DELAY * 2);

    expect(state()).toBe("idle - none");
    expect(fetch).not.toHaveBeenCalled();
  });

  it("asks once the key has rested for the delay, then is ready with the answer", async () => {
    const { fetch, pending, rendered } = setup("al");
    await rendered;

    await elapse(DELAY - 1);
    expect(fetch).not.toHaveBeenCalled();
    expect(state()).toBe("loading - none");

    await elapse(1);
    expect(fetch).toHaveBeenCalledTimes(1);
    pending[0]?.resolve("albums");
    await settle();

    expect(state()).toBe("ready albums none");
  });

  it("drops a key that changes before the delay: only the latest is asked", async () => {
    const { fetch, pending, type, rendered } = setup("a");
    await rendered;

    await elapse(100);
    type("al");
    await elapse(100);
    type("alb");
    await elapse(DELAY);

    expect(fetch).toHaveBeenCalledTimes(1);
    expect(pending.map((read) => read.query)).toEqual(["alb"]);
  });

  it("ignores the answer of a stale request and keeps the last answer while the next is read", async () => {
    const { pending, type, rendered } = setup("a");
    await rendered;
    await elapse(DELAY);
    pending[0]?.resolve("first");
    await settle();

    type("b");
    await elapse(DELAY);
    type("c");
    await elapse(DELAY);
    expect(state()).toBe("loading first none");

    // "b" answers after "c" was asked: it is stale and never shows.
    pending[1]?.resolve("stale");
    await settle();
    expect(state()).toBe("loading first none");

    pending[2]?.resolve("third");
    await settle();
    expect(state()).toBe("ready third none");
  });

  it("reports a failure of the current key and keeps the last answer that arrived", async () => {
    const { pending, type, rendered } = setup("a");
    await rendered;
    await elapse(DELAY);
    pending[0]?.resolve("first");
    await settle();

    type("b");
    await elapse(DELAY);
    pending[1]?.reject("offline");
    await settle();

    expect(state()).toBe("error first offline");
  });

  it("asks the new key again after going idle", async () => {
    const { fetch, type, rendered } = setup("a");
    await rendered;
    await elapse(DELAY);

    type(null);
    expect(state()).toBe("idle - none");
    type("a");
    await elapse(DELAY);

    expect(fetch).toHaveBeenCalledTimes(2);
  });
});
