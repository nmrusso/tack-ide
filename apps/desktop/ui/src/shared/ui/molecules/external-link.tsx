import type { AnchorHTMLAttributes, ReactNode } from "react";
import { cn } from "@/shared/lib/utils";

export interface ExternalLinkProps
  extends Omit<AnchorHTMLAttributes<HTMLAnchorElement>, "href" | "onClick" | "title" | "aria-label"> {
  href: string;
  /** Opens the address outside the app (the browser); the app's window never navigates. */
  onOpen: (href: string) => unknown;
  /** Accessible name and tooltip, when the text alone does not say where it goes. */
  label?: string | undefined;
  children: ReactNode;
}

/** A web link that opens in the browser, never in the app's window. */
export function ExternalLink({ href, onOpen, label, children, className, ...rest }: ExternalLinkProps) {
  return (
    <a
      {...rest}
      href={href}
      aria-label={label}
      title={label}
      onClick={(event) => {
        event.preventDefault();
        void onOpen(href);
      }}
      className={cn("underline-offset-4 hover:underline", className)}
    >
      {children}
    </a>
  );
}
