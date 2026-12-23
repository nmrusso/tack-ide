import { Maximize, Scan } from "lucide-react";
import { useState, type ReactNode } from "react";
import { MAX_PICTURE_PIXELS, pictureSize, pictureState, type PixelSize } from "@/shared/lib/imageSize";
import { cn } from "@/shared/lib/utils";
import { Button } from "@/shared/ui/atoms/button";

/** The view's texts, in the user's language. */
export interface ImageViewLabels {
  /** The button that shows it whole, in the room there is. */
  fit: string;
  /** The button that shows it at its own size. */
  actual: string;
  /** Instead of a picture that cannot be drawn. */
  failed: string;
  /** Instead of a picture too large to draw; `limit` is in millions of pixels. */
  tooLarge: (size: PixelSize & { limit: number }) => string;
}

interface ImageSize {
  /** Shown at its own size, not fitted. */
  isActual: boolean;
  onToggle: () => void;
  labels: ImageViewLabels;
}

/** Shows the picture at its own size, or fits it again: what a click on it does, for the keyboard. */
export function ImageSizeButton({ isActual, onToggle, labels }: ImageSize) {
  const Icon = isActual ? Scan : Maximize;
  return (
    <Button variant="ghost" size="xs" onClick={onToggle}>
      <Icon aria-hidden />
      {isActual ? labels.fit : labels.actual}
    </Button>
  );
}

/**
 * The picture, whole in the room there is or at its own size (it scrolls when it does not fit); a click
 * changes it. One too large to draw says so, with `action`: what can be done instead.
 */
export function ImageStage({ src, alt, isActual, onToggle, labels, action }: ImageSize & { src: string; alt: string; action?: ReactNode }) {
  const [failed, setFailed] = useState<string | null>(null);
  const size = pictureSize(src);
  const state = pictureState(src);
  if (size && state === "tooLarge") {
    return (
      <div className="flex flex-col items-start gap-3 p-4 text-sm text-muted-foreground">
        <p>{labels.tooLarge({ ...size, limit: MAX_PICTURE_PIXELS / 1_000_000 })}</p>
        {action}
      </div>
    );
  }
  if (state === "unknown" || failed === src) {
    return (
      <p role="alert" className="p-4 text-sm text-muted-foreground">
        {labels.failed}
      </p>
    );
  }
  return (
    // Centered by its own margins: one larger than the room scrolls from its first pixel.
    <div className="flex min-h-0 min-w-0 flex-1 overflow-auto p-3">
      <img
        src={src}
        alt={alt}
        data-size={isActual ? "actual" : "fit"}
        onClick={onToggle}
        onError={() => {
          setFailed(src);
        }}
        className={cn("m-auto", isActual ? "max-w-none cursor-zoom-out" : "max-h-full max-w-full cursor-zoom-in object-contain")}
      />
    </div>
  );
}

/** A picture on its own, fitted until asked for its own size, with the button for it in a bar above. */
export function ImageView({ src, alt, labels, action }: { src: string; alt: string; labels: ImageViewLabels; action?: ReactNode }) {
  const [isActual, setIsActual] = useState(false);
  const size: ImageSize = {
    isActual,
    labels,
    onToggle: () => {
      setIsActual((actual) => !actual);
    },
  };
  return (
    <div className="flex min-h-0 min-w-0 flex-1 flex-col">
      {pictureState(src) === "drawable" && (
        <div className="flex shrink-0 items-center justify-end border-b border-border px-2 py-0.5">
          <ImageSizeButton {...size} />
        </div>
      )}
      <ImageStage src={src} alt={alt} {...size} action={action} />
    </div>
  );
}
