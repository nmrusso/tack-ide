import { vi } from "vitest";

/** jsdom has no ResizeObserver: this one only fires when a test calls `triggerResize()`. */
class FakeResizeObserver implements ResizeObserver {
  static active = new Set<FakeResizeObserver>();
  private readonly callback: ResizeObserverCallback;
  private readonly targets = new Set<Element>();

  constructor(callback: ResizeObserverCallback) {
    this.callback = callback;
  }

  observe(target: Element): void {
    this.targets.add(target);
    FakeResizeObserver.active.add(this);
  }

  unobserve(target: Element): void {
    this.targets.delete(target);
  }

  disconnect(): void {
    this.targets.clear();
    FakeResizeObserver.active.delete(this);
  }

  fire(): void {
    if (this.targets.size === 0) return;
    const entries: ResizeObserverEntry[] = [...this.targets].map((target) => ({
      target,
      contentRect: target.getBoundingClientRect(),
      borderBoxSize: [],
      contentBoxSize: [],
      devicePixelContentBoxSize: [],
    }));
    this.callback(entries, this);
  }
}

/** Installs the fake as the global `ResizeObserver`; undo with `vi.unstubAllGlobals()`. */
export function installFakeResizeObserver(): void {
  FakeResizeObserver.active.clear();
  vi.stubGlobal("ResizeObserver", FakeResizeObserver);
}

/** Fires every observer that is observing something, as if their elements changed size. */
export function triggerResize(): void {
  for (const observer of FakeResizeObserver.active) observer.fire();
}
