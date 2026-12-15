import { act, render, screen, within } from "@testing-library/react";
import type { IDockviewPanelHeaderProps } from "dockview-react";
import { StrictMode } from "react";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { registerDiffPaneKind, useChangesStore } from "@/features/changes";
import { changeSet, fileChange, onBranchDiff } from "@/features/changes/testing";
import { EMPTY_PANEL } from "@/features/layout";
import { PaneHeader } from "./PaneHeader";

/** The diff's pane kind, as the changes feature registers it (`diff:changes`, component `diff`). */
const DIFF_PANEL = "diff";
let unregister: () => void = () => undefined;
beforeEach(() => {
  unregister = registerDiffPaneKind();
});
afterEach(() => {
  unregister();
});

const LONG = "apps/web/test/checkout/integration/[ABC-123-TC]-cart-coupons-with-free-shipping-threshold.test.vitest.ts";

/** The part of dockview's panel api a header reads. */
function headerProps(id: string, component: string): IDockviewPanelHeaderProps {
  return {
    api: { id, component, group: { id: "pane-1" }, getParameters: () => ({}) },
    containerApi: {},
    params: {},
    tabLocation: "header",
  } as unknown as IDockviewPanelHeaderProps;
}

function renderHeader(id: string, component: string) {
  return render(
    <StrictMode>
      <PaneHeader {...headerProps(id, component)} />
    </StrictMode>,
  );
}

describe("pane header", () => {
  it("keeps the diff's actions apart from its title, which keeps the file name and gives the full path as tooltip", () => {
    const file = fileChange(LONG, "added");
    act(() => {
      useChangesStore.setState({
        diff: { source: onBranchDiff(changeSet(), file), status: "loading", left: null, right: null, error: null },
      });
    });
    renderHeader("diff", DIFF_PANEL);

    const title = screen.getByTitle(LONG);
    expect(title.querySelector("[data-path-part=tail]")).toHaveTextContent(
      "[ABC-123-TC]-cart-coupons-with-free-shipping-threshold.test.vitest.ts",
    );
    // What it is stays for screen readers.
    expect(screen.getByText(`Diff of ${LONG}`)).toHaveClass("sr-only");

    // The actions never shrink: they stay whole however narrow the pane gets.
    const actions = document.querySelector<HTMLElement>("[data-pane-actions]");
    if (!actions) throw new Error("no actions");
    expect(actions).toHaveClass("shrink-0");
    expect(within(actions).getAllByRole("button").map((button) => button.getAttribute("aria-label"))).toEqual([
      "Open in a new window",
      "Maximize the diff",
      "Close the diff",
    ]);
    expect(title.closest("[data-pane-title]")).toHaveClass("min-w-0", "flex-1");
  });

  it("keeps the actions whole in every header", () => {
    renderHeader("empty-1", EMPTY_PANEL);
    const actions = document.querySelector("[data-pane-actions]");
    expect(actions).toHaveClass("shrink-0");
    expect(within(actions as HTMLElement).getAllByRole("button")).toHaveLength(2);
  });
});
