import { cn } from "@/shared/lib/utils";

/**
 * The app's logo: a sail shaped like a prompt's `>` over a hull that is its cursor. Decorative: the app's
 * name is in the text next to it. The same drawing as `src-tauri/icons/tack-ide.svg`, in the logo's own
 * colors whatever the theme.
 */
export function BrandMark({ className }: { className?: string }) {
  return (
    <svg viewBox="0 0 512 512" aria-hidden="true" className={cn("size-16 shrink-0", className)}>
      <rect width="512" height="512" rx="116" fill="#17181b" />
      <path d="M168 96 L356 236 L168 322 L236 224 Z" fill="#f59a3c" />
      <path d="M112 360 H400 L360 416 H152 Z" fill="#f6f1ea" />
    </svg>
  );
}
