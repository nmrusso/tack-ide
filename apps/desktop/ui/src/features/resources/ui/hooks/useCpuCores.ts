import { useTranslation } from "react-i18next";
import { useResourcesStore } from "@/features/resources/ui/stores/resourcesStore";
import { coresUsed } from "../../domain/usageFormat";

/**
 * A CPU figure's tooltip: how many of the machine's cores it is ("1.3 of 16 cores"); `undefined`
 * before it is known.
 */
export function useCpuCores(): (percent: number | null) => string | undefined {
  const { t, i18n } = useTranslation();
  const cpuCount = useResourcesStore((s) => s.cpuCount);
  return (percent) =>
    percent === null
      ? undefined
      : t("resources.cores", { cores: coresUsed(percent, cpuCount, i18n.language), count: cpuCount });
}
