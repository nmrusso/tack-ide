import { act, screen } from "@testing-library/react";
import { describe, expect, it, vi } from "vitest";
import { renderApp } from "@/shared/testing/renderApp";
import { settle } from "@/shared/testing/settle";
import { useAsyncSubmit } from "./useAsyncSubmit";

type Refusal = "taken" | "tooLong";

/** A task the test settles by hand: `resolve(null)` succeeds, `resolve(kind)` refuses. */
function deferred() {
  let resolve: (value: Refusal | null) => void = () => undefined;
  const promise = new Promise<Refusal | null>((done) => {
    resolve = done;
  });
  return { promise, resolve };
}

function setup() {
  const tasks: ReturnType<typeof deferred>[] = [];
  const task = vi.fn(() => {
    const next = deferred();
    tasks.push(next);
    return next.promise;
  });
  const onDone = vi.fn();
  function Form() {
    const submit = useAsyncSubmit<Refusal>();
    return (
      <div>
        <button
          type="button"
          onClick={() => {
            submit.run(task, onDone);
          }}
        >
          Save
        </button>
        <button
          type="button"
          onClick={() => {
            submit.setError("tooLong");
          }}
        >
          Check
        </button>
        <p data-testid="state">{`${submit.busy ? "busy" : "idle"} ${submit.error ?? "none"}`}</p>
      </div>
    );
  }
  return { tasks, task, onDone, rendered: renderApp(Form) };
}

const state = () => screen.getByTestId("state").textContent;

describe("useAsyncSubmit", () => {
  it("is busy while the task runs and calls onDone when it succeeds", async () => {
    const { tasks, onDone, rendered } = setup();
    const { user } = await rendered;

    await user.click(screen.getByRole("button", { name: "Save" }));
    expect(state()).toBe("busy none");

    act(() => {
      tasks[0]?.resolve(null);
    });
    await settle();
    expect(onDone).toHaveBeenCalledTimes(1);
  });

  it("keeps a refusal as the error and is idle again, so the form can retry", async () => {
    const { tasks, onDone, task, rendered } = setup();
    const { user } = await rendered;

    await user.click(screen.getByRole("button", { name: "Save" }));
    act(() => {
      tasks[0]?.resolve("taken");
    });
    await settle();
    expect(state()).toBe("idle taken");
    expect(onDone).not.toHaveBeenCalled();

    await user.click(screen.getByRole("button", { name: "Save" }));
    expect(task).toHaveBeenCalledTimes(2);
    expect(state()).toBe("busy none");
  });

  it("runs one task at a time: a second submit while busy is ignored", async () => {
    const { task, rendered } = setup();
    const { user } = await rendered;

    await user.click(screen.getByRole("button", { name: "Save" }));
    await user.click(screen.getByRole("button", { name: "Save" }));

    expect(task).toHaveBeenCalledTimes(1);
  });

  it("takes an error found before running (validation)", async () => {
    const { rendered } = setup();
    const { user } = await rendered;

    await user.click(screen.getByRole("button", { name: "Check" }));

    expect(state()).toBe("idle tooLong");
  });
});
