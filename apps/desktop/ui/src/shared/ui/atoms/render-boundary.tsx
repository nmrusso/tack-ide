import { Component, type ReactNode } from "react";

export interface RenderBoundaryProps {
  children: ReactNode;
  /** Shown instead of `children` once they failed; `retry` draws them again. */
  fallback: (retry: () => void) => ReactNode;
  /** What the children show: they are drawn again when any of these changes. */
  resetKeys?: readonly unknown[] | undefined;
}

interface RenderBoundaryState {
  failed: boolean;
  /** Failed in this very pass: with the keys it has now, changed or not. */
  justFailed: boolean;
  resetKeys: readonly unknown[];
}

const NO_KEYS: readonly unknown[] = [];

const sameKeys = (a: readonly unknown[], b: readonly unknown[]) =>
  a.length === b.length && a.every((key, index) => Object.is(key, b[index]));

/**
 * Keeps an error thrown while drawing its children inside this part of the window: without one, React
 * removes everything under the root. The root logs the error (`renderErrorLog`), not the boundary.
 */
export class RenderBoundary extends Component<RenderBoundaryProps, RenderBoundaryState> {
  override state: RenderBoundaryState = { failed: false, justFailed: false, resetKeys: this.props.resetKeys ?? NO_KEYS };

  static getDerivedStateFromError(): Partial<RenderBoundaryState> {
    return { failed: true, justFailed: true };
  }

  static getDerivedStateFromProps(props: RenderBoundaryProps, state: RenderBoundaryState): RenderBoundaryState | null {
    const resetKeys = props.resetKeys ?? NO_KEYS;
    if (state.justFailed) return { failed: true, justFailed: false, resetKeys };
    return sameKeys(resetKeys, state.resetKeys) ? null : { failed: false, justFailed: false, resetKeys };
  }

  private readonly retry = () => {
    this.setState({ failed: false });
  };

  override render(): ReactNode {
    return this.state.failed ? this.props.fallback(this.retry) : this.props.children;
  }
}
