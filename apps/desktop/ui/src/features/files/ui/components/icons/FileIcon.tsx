import type { EntryKindView } from "@/bindings";
import { cn } from "@/shared/lib/utils";
import { iconName } from "../../../domain/iconName";

/** The bundled SVGs by icon name (`typescript` → its URL; small ones are inlined as data URLs). */
const ICON_URLS: Readonly<Record<string, string>> = Object.fromEntries(
  Object.entries(
    import.meta.glob<string>("./material/*.svg", { eager: true, query: "?url", import: "default" }),
  ).map(([file, url]) => [file.slice("./material/".length, -".svg".length), url]),
);

interface FileIconProps {
  name: string;
  kind: EntryKindView;
  expanded?: boolean;
  className?: string;
}

/** A fixed icon per file type or folder name, from the bundled Material Icon Theme subset. */
export function FileIcon({ name, kind, expanded = false, className }: FileIconProps) {
  const icon = iconName(name, kind, expanded);
  return (
    <img
      src={ICON_URLS[icon]}
      alt=""
      aria-hidden
      data-icon={icon}
      draggable={false}
      className={cn("size-4 shrink-0", className)}
    />
  );
}
