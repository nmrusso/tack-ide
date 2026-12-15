import { act, renderHook } from "@testing-library/react";
import { StrictMode } from "react";
import { afterEach, describe, expect, it, vi } from "vitest";
import { sharedSubscription } from "@/shared/lib/subscription";
import { useSharedSubscription, useSubscription } from "./useSubscription";

/**
 * A fake `listen`: each call is one pending subscription the test resolves (or rejects) when it
 * wants; `active()` counts the ones listening and not ended.
 */
function fakeListen() {
  const pending: { resolve: (stop: () => void) => void; reject: (error: Error) => void }[] = [];
  let active = 0;
  const signals: AbortSignal[] = [];
  const listen = vi.fn(
    (signal: AbortSignal) =>
      new Promise<() => void>((resolve, reject) => {
        signals.push(signal);
        pending.push({ resolve, reject });
      }),
  );
  const listening = () => {
    active += 1;
    let ended = false;
    return () => {
      if (ended) return;
      ended = true;
      active -= 1;
    };
  };
  return {
    listen,
    signals,
    active: () => active,
    /** Every call so far starts listening. */
    async resolveAll() {
      await act(async () => {
        for (const call of pending.splice(0)) call.resolve(listening());
        await Promise.resolve();
      });
    },
    async rejectAll() {
      await act(async () => {
        for (const call of pending.splice(0)) call.reject(new Error("no event bridge"));
        await Promise.resolve();
      });
    },
  };
}

const strict = { wrapper: StrictMode };

afterEach(() => {
  vi.restoreAllMocks();
});

describe("useSubscription", () => {
  it("listens once while mounted (StrictMode) and stops on unmount", async () => {
    const fake = fakeListen();
    const { unmount } = renderHook(() => {
      useSubscription(fake.listen);
    }, strict);
    await fake.resolveAll();
    expect(fake.active()).toBe(1);

    unmount();

    expect(fake.active()).toBe(0);
  });

  it("stops a listen that resolves after unmount right away", async () => {
    const fake = fakeListen();
    const { unmount } = renderHook(() => {
      useSubscription(fake.listen);
    }, strict);
    unmount();

    await fake.resolveAll();

    expect(fake.active()).toBe(0);
    expect(fake.signals.every((signal) => signal.aborted)).toBe(true);
  });

  it("subscribes again when its key changes, and not at all when null", async () => {
    const fake = fakeListen();
    const initialProps: { root: string | null } = { root: "/a" };
    const { rerender } = renderHook(({ root }) => {
      useSubscription(root === null ? null : fake.listen, root);
    }, { initialProps });
    await fake.resolveAll();
    expect(fake.listen).toHaveBeenCalledTimes(1);

    rerender({ root: "/b" });
    await fake.resolveAll();
    expect(fake.listen).toHaveBeenCalledTimes(2);
    expect(fake.active()).toBe(1);

    rerender({ root: null });
    expect(fake.active()).toBe(0);
  });

  it("warns when it cannot listen, a synchronous throw included", async () => {
    const warn = vi.spyOn(console, "warn").mockImplementation(() => undefined);
    renderHook(() => {
      useSubscription(() => {
        throw new Error("no event bridge");
      });
    });
    await act(async () => {
      await Promise.resolve();
    });

    expect(warn).toHaveBeenCalled();
  });
});

describe("useSharedSubscription", () => {
  it("listens once for several users and stops with the last one", async () => {
    const fake = fakeListen();
    const shared = sharedSubscription(fake.listen, "test events");
    const first = renderHook(() => {
      useSharedSubscription(shared);
    }, strict);
    const second = renderHook(() => {
      useSharedSubscription(shared);
    }, strict);
    await fake.resolveAll();
    expect(fake.active()).toBe(1);

    first.unmount();
    expect(fake.active()).toBe(1);
    second.unmount();
    expect(fake.active()).toBe(0);
  });

  it("stops a listen that resolves after the last user went", async () => {
    const fake = fakeListen();
    const shared = sharedSubscription(fake.listen, "test events");
    const { unmount } = renderHook(() => {
      useSharedSubscription(shared);
    }, strict);
    unmount();

    await fake.resolveAll();

    expect(fake.active()).toBe(0);
  });

  it("does not listen while disabled", () => {
    const fake = fakeListen();
    const shared = sharedSubscription(fake.listen, "test events");
    renderHook(() => {
      useSharedSubscription(shared, false);
    }, strict);

    expect(fake.listen).not.toHaveBeenCalled();
  });
});

describe("sharedSubscription", () => {
  it("ensure settles once listening and listens only once", async () => {
    const fake = fakeListen();
    const shared = sharedSubscription(fake.listen, "test events");
    let ready = false;
    void shared.ensure().then(() => (ready = true));
    void shared.ensure();
    await act(async () => {
      await Promise.resolve();
    });
    expect(ready).toBe(false);

    await fake.resolveAll();

    expect(ready).toBe(true);
    expect(fake.listen).toHaveBeenCalledTimes(1);
    expect(fake.active()).toBe(1);
    shared.stop();
    expect(fake.active()).toBe(0);
  });

  it("tries again after a failed listen", async () => {
    const fake = fakeListen();
    const shared = sharedSubscription(fake.listen, "test events");
    const failed = shared.ensure();
    await fake.rejectAll();
    await expect(failed).rejects.toThrow("no event bridge");

    const again = shared.ensure();
    await fake.resolveAll();

    await expect(again).resolves.toBeUndefined();
    expect(fake.listen).toHaveBeenCalledTimes(2);
    expect(fake.active()).toBe(1);
  });
});
