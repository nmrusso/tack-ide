import { screen } from "@testing-library/react";
import { describe, expect, it, vi } from "vitest";
import { renderApp } from "@/shared/testing/renderApp";
import { Alert } from "./alert";

describe("Alert", () => {
  it("says what failed, with its title and detail, as an alert", async () => {
    await renderApp(() => (
      <Alert title="Could not open the folder" detail={<code>/work/alpha</code>}>
        The folder does not exist.
      </Alert>
    ));
    const alert = screen.getByRole("alert");
    expect(alert).toHaveTextContent("Could not open the folder");
    expect(alert).toHaveTextContent("The folder does not exist.");
    expect(alert).toHaveTextContent("/work/alpha");
    expect(alert.className).toMatch(/\bborder-destructive\/50\b/);
    expect(screen.queryByRole("button")).not.toBeInTheDocument();
  });

  it("offers its action and its dismiss button with the labels it is given", async () => {
    const onRetry = vi.fn();
    const onDismiss = vi.fn();
    const { user } = await renderApp(() => (
      <Alert action={{ label: "Try again", onClick: onRetry }} dismissLabel="Dismiss" onDismiss={onDismiss}>
        git could not tell the branch.
      </Alert>
    ));
    await user.click(screen.getByRole("button", { name: "Try again" }));
    expect(onRetry).toHaveBeenCalledOnce();
    await user.click(screen.getByRole("button", { name: "Dismiss" }));
    expect(onDismiss).toHaveBeenCalledOnce();
  });

  it("has no dismiss button without a label for it", async () => {
    await renderApp(() => <Alert onDismiss={() => undefined}>Something went wrong.</Alert>);
    expect(screen.queryByRole("button")).not.toBeInTheDocument();
  });
});
