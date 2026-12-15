import { Layers } from "lucide-react";
import { useTranslation } from "react-i18next";
import { LabeledSelect } from "@/shared/ui/molecules/labeled-select";
import { useArtifactsStore } from "@/features/workflows/ui/stores/artifactsStore";

/**
 * The feature folder the artifacts resolve with (Spec Kit, Kiro): Auto (named like the branch, else
 * the most recent one) or one picked. Only when the profile has feature folders.
 */
export function FeaturePicker() {
  const { t } = useTranslation();
  const features = useArtifactsStore((s) => s.features);
  const picked = useArtifactsStore((s) => s.pickedFeature);
  const pickFeature = useArtifactsStore((s) => s.pickFeature);

  if (!features?.dir) return null;
  // What the rule picks: the one in use while nothing is picked.
  const auto = picked === null ? features.current : (features.branchFeature ?? features.features[0]?.name ?? null);

  return (
    <LabeledSelect
      icon={Layers}
      label={t("workflows.feature.label")}
      title={features.dir}
      value={picked}
      unsetLabel={auto === null ? t("workflows.feature.autoNone") : t("workflows.feature.auto", { name: auto })}
      options={features.features.map((feature) => feature.name)}
      onValueChange={(name) => {
        void pickFeature(name);
      }}
    />
  );
}
