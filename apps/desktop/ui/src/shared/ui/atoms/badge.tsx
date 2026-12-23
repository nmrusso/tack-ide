import type { ComponentProps } from "react";
import { cva, type VariantProps } from "class-variance-authority";
import { Slot } from "radix-ui";
import { cn } from "@/shared/lib/utils";

const badgeVariants = cva("inline-flex shrink-0 items-center gap-0.5 px-1 tabular-nums", {
  variants: {
    /** `soft`: a tinted chip (counters); `outline`: a bordered chip (progress). */
    variant: {
      soft: "rounded-sm",
      outline: "rounded border font-mono",
    },
    tone: {
      neutral: "",
      info: "",
      success: "",
      warning: "",
      danger: "",
    },
    /** `sm` 12px; `xs` 10px. Both one line (16px) high. */
    size: {
      sm: "text-xs leading-4",
      xs: "text-[10px] leading-4",
    },
  },
  compoundVariants: [
    { variant: "soft", tone: "neutral", className: "text-muted-foreground" },
    { variant: "soft", tone: "info", className: "bg-info/15 font-medium text-info" },
    { variant: "soft", tone: "success", className: "bg-success/15 font-medium text-success" },
    { variant: "soft", tone: "warning", className: "bg-warning/15 font-medium text-warning" },
    { variant: "soft", tone: "danger", className: "bg-destructive/15 font-semibold text-destructive" },
    { variant: "outline", tone: "neutral", className: "border-border text-muted-foreground" },
    { variant: "outline", tone: "info", className: "border-info/40 text-info" },
    { variant: "outline", tone: "success", className: "border-success/40 text-success" },
    { variant: "outline", tone: "warning", className: "border-warning/50 text-warning" },
    { variant: "outline", tone: "danger", className: "border-destructive/50 text-destructive" },
  ],
  defaultVariants: { variant: "soft", tone: "neutral", size: "sm" },
});

type BadgeProps = ComponentProps<"span"> &
  VariantProps<typeof badgeVariants> & {
    /** Lends the look to its one child (a button that opens what the badge counts). */
    asChild?: boolean;
  };

/**
 * A small chip with a count or a short state (`3/8`, an icon and `2`). Its accessible name and
 * role come from the caller.
 */
export function Badge({ variant, tone, size, asChild = false, className, ...props }: BadgeProps) {
  const Comp = asChild ? Slot.Root : "span";
  return <Comp className={cn(badgeVariants({ variant, tone, size }), className)} {...props} />;
}
