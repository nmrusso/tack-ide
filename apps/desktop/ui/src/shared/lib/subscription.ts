/**
 * Backend event subscriptions (TECHNICAL.md §5): the one place that knows a Tauri `listen` resolves
 * to its unsubscribe function, possibly after whoever asked for it has gone.
 */

/**
 * Starts a subscription (or any resource that is released later, such as a watch) and resolves to
 * the function that ends it. `signal` aborts once the subscription is no longer wanted, so work that
 * follows it (a first load) can stop.
 */
export type Subscribe = (signal: AbortSignal) => Promise<() => void>;

/** Calls `subscribe`, a synchronous throw (no event bridge) turned into a rejection. */
function attempt(subscribe: Subscribe, signal: AbortSignal): Promise<() => void> {
  try {
    return subscribe(signal);
  } catch (error) {
    return Promise.reject(error instanceof Error ? error : new Error(String(error)));
  }
}

/** A running subscription: `ready` settles once it listens (or failed); `end` stops it either way. */
interface Running {
  ready: Promise<void>;
  end: () => void;
}

function run(subscribe: Subscribe): Running {
  const controller = new AbortController();
  let stop: (() => void) | undefined;
  const ready = attempt(subscribe, controller.signal).then((started) => {
    if (controller.signal.aborted) started();
    else stop = started;
  });
  return {
    ready,
    end: () => {
      controller.abort();
      stop?.();
      stop = undefined;
    },
  };
}

/**
 * Starts `subscribe` and returns the function that ends it, whether or not it listens yet: one that
 * starts listening after its end is ended right away. A failure goes to `onError`.
 */
export function subscribeUntilEnded(subscribe: Subscribe, onError: (error: unknown) => void): () => void {
  const running = run(subscribe);
  running.ready.catch(onError);
  return running.end;
}

/** One subscription shared by several users (and by code outside React). */
export interface SharedSubscription {
  /** Listens unless it already does (again after a failure); settles once it listens or failed. */
  ensure: () => Promise<void>;
  /** Keeps it listening until every holder has released it; returns this holder's release. */
  hold: () => () => void;
  /** Stops listening now, whoever holds it. */
  stop: () => void;
}

/**
 * A subscription listened once for every user: the first holder (or `ensure`) starts it, the last
 * release stops it. `what` names it in the warning a failed hold logs.
 */
export function sharedSubscription(subscribe: Subscribe, what: string): SharedSubscription {
  let running: Running | null = null;
  let holders = 0;

  const ensure = () => {
    if (running === null) {
      const started = run(subscribe);
      running = started;
      // A failed attempt is forgotten so the next user tries again.
      started.ready.catch(() => {
        if (running === started) running = null;
      });
    }
    return running.ready;
  };

  const stop = () => {
    running?.end();
    running = null;
  };

  return {
    ensure,
    stop,
    hold: () => {
      holders += 1;
      ensure().catch((error: unknown) => {
        console.warn(`cannot listen to ${what}`, error);
      });
      let released = false;
      return () => {
        if (released) return;
        released = true;
        holders -= 1;
        if (holders === 0) stop();
      };
    },
  };
}
