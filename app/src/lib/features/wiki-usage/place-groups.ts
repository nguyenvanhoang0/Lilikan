// Bốn nhóm chỗ dùng dưới dạng `PlaceGroups` nhận (phiếu P-B67).
import { t } from "../../i18n/translate";
import type { PlaceGroup } from "./PlaceGroups.svelte";
import type { UsageGroup } from "./usage";

export function usagePlaceGroups(usage: readonly UsageGroup[]): PlaceGroup[] {
  return usage.map(({ kind, places }) => ({
    key: kind,
    label: t(`wiki_usage.group.${kind}`),
    icon: kind,
    places,
  }));
}
