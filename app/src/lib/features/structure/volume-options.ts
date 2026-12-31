// Danh sách Quyển đích của hộp Dời và hộp Gom (phiếu P-B79).
import { t } from "../../i18n/translate";
import type { VolumeId } from "../../types/gen/VolumeId";
import type { ChoiceOption } from "../../ui/overlay/choice";
import { volumeLabel } from "./labels";
import type { Structure, TargetVolume } from "./structure";

// «Chương ngoài Quyển» chỉ có ở hộp Dời: hộp Gom lấy Chương từ chính chỗ đó.
export function volumeOptions(
  structure: Structure,
  use: "move" | "gather",
): ChoiceOption[] {
  const counts = new Map<VolumeId | null, number>();
  for (const { volume_id } of structure.chapters)
    counts.set(volume_id, (counts.get(volume_id) ?? 0) + 1);
  const counted = (volume: VolumeId | null) =>
    t("structure.count.chapters", { count: counts.get(volume) ?? 0 });
  return [
    ...structure.volumes.map(({ volume_id }) => ({
      value: volume_id,
      label: volumeLabel(structure, volume_id),
      description: counted(volume_id),
    })),
    ...(use === "move"
      ? [
          {
            value: "outside",
            label: volumeLabel(structure, null),
            description: counted(null),
          },
        ]
      : []),
    // Luôn có, kể cả khi Truyện đang có Quyển trống: chỉ lõi biết Quyển nào thật sự trống để mở lại (phiếu P-A96).
    {
      value: "new",
      label: t("structure.volume.new"),
      description: t(`structure.volume.new_hint_${use}`),
    },
  ];
}

export function volumeValue(value: string): TargetVolume {
  if (value === "outside") return null;
  return value === "new" ? "new" : (value as VolumeId);
}
