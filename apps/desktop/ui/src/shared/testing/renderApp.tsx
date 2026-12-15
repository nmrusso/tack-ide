import { render, type RenderResult } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { type ComponentType, StrictMode } from "react";
import { settle } from "./settle";

export interface RenderedApp {
  readonly user: ReturnType<typeof userEvent.setup>;
  readonly view: RenderResult;
}

/**
 * Renders the app root (passed in: `shared` does not know the composition root) and lets its startup
 * loads settle. `strict` (the default) renders it as `main.tsx` does: effects run, clean up and run
 * again.
 */
export async function renderApp(App: ComponentType, { strict = true }: { strict?: boolean } = {}): Promise<RenderedApp> {
  const user = userEvent.setup();
  const view = render(
    strict ? (
      <StrictMode>
        <App />
      </StrictMode>
    ) : (
      <App />
    ),
  );
  await settle();
  return { user, view };
}
