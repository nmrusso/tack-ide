import { describe, expect, it } from "vitest";
import { create } from "zustand";
import { resetStores } from "./resetStores";

interface CounterState {
  count: number;
  bump: () => void;
}

const useCounterStore = create<CounterState>()((set) => ({
  count: 0,
  bump: () => {
    set((state) => ({ count: state.count + 1 }));
  },
}));

describe("resetStores", () => {
  it("puts every store back to the state it was created with, actions included", () => {
    useCounterStore.getState().bump();
    useCounterStore.setState({ bump: () => undefined });

    resetStores();

    expect(useCounterStore.getState().count).toBe(0);
    useCounterStore.getState().bump();
    expect(useCounterStore.getState().count).toBe(1);
  });

  // Sequential on purpose: the previous test left the counter at 1, the shared setup resets it.
  it("runs before every test (the shared setup), so no test sees another's state", () => {
    expect(useCounterStore.getState().count).toBe(0);
  });
});
