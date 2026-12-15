import { Channel } from "@tauri-apps/api/core";
import { commands, OUTPUT_TAKE_EVERY_BYTES, OUTPUT_TAKE_EVERY_MESSAGES } from "@/bindings";

/**
 * Channels for what a process prints (a terminal's bytes, a language server's messages). The backend
 * sends only so much ahead of what the page took and then makes the process wait, so everything that
 * arrives must be taken in the end: shown, or thrown away because nobody shows it any more.
 */

/** Gets one message. `taken` says the page is done with it (at once, or when it is shown); once counts. */
export type OutputListener<T> = (message: T, taken: () => void) => void;

/** A process's raw output, as bytes. */
export type ByteOutputListener = OutputListener<Uint8Array>;

/**
 * A channel whose messages go to `listener`, `sizeOf` bytes each. What was taken is told to the
 * backend in batches: a call for each message would cost more than the message.
 */
export function outputChannel<T>(sizeOf: (message: T) => number, listener: OutputListener<T>): Channel<T> {
  /** Messages taken since the channel opened; the backend counts them in 32 bits too. */
  let taken = 0;
  let untoldMessages = 0;
  let untoldBytes = 0;
  const take = (size: number) => {
    taken = (taken + 1) >>> 0;
    untoldMessages += 1;
    untoldBytes += size;
    if (untoldMessages < OUTPUT_TAKE_EVERY_MESSAGES && untoldBytes < OUTPUT_TAKE_EVERY_BYTES) return;
    untoldMessages = 0;
    untoldBytes = 0;
    // The count is of all of them: the next call makes up for one that failed.
    commands.acknowledgeOutput({ channelId: channel.id, taken }).catch((error: unknown) => {
      console.warn("cannot acknowledge output", error);
    });
  };
  const channel = new Channel<T>((message) => {
    let done = false;
    const takeOnce = () => {
      if (done) return;
      done = true;
      take(sizeOf(message));
    };
    try {
      listener(message, takeOnce);
    } catch (error) {
      // Thrown on, it would stop the channel: every later message would wait for this one.
      console.error("output listener failed", error);
      takeOnce();
    }
  });
  return channel;
}

/** A channel for a terminal's raw output. */
export function byteOutputChannel(listener: ByteOutputListener): Channel<ArrayBuffer> {
  return outputChannel<ArrayBuffer>(
    (chunk) => chunk.byteLength,
    (chunk, taken) => {
      listener(new Uint8Array(chunk), taken);
    },
  );
}
