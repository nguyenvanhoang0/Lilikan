// Một công cụ đang tắt ở phạm vi đang xem: câu báo và lối tới đúng chỗ bật (phiếu P-F62, hàng 7, 12).
import type { ScopeFeatures } from "../bridge/scope-features";
import { t } from "../i18n/translate";
import type { StoryId } from "../types/gen/StoryId";
import type { VolumeId } from "../types/gen/VolumeId";

export interface ToolOff {
  // Mã mô-đun đang tắt, như `m04_tl`.
  readonly module: string;
  // Truyện đang xem; `null` là nơi không thuộc Truyện nào.
  readonly story: string | null;
  // Có khi Truyện bật mà riêng Quyển này tắt.
  readonly volume?: { readonly id: string; readonly name: string } | undefined;
  // Công cụ đang xem, khi nó tắt theo `module`.
  readonly dependent?: string | undefined;
}

// Hai công cụ có công tắc theo cả Thư viện ở Cài đặt › Công cụ.
const LIBRARY_SETTINGS: Readonly<Record<string, string>> = {
  m08_journey: "journey",
  m10_tr: "loose_drafts",
};

const nameOf = (module: string): string => t(`toolset.module.${module}`);

export function toolOffText({
  module,
  story,
  volume,
  dependent,
}: ToolOff): string {
  const name = nameOf(module);
  const off = volume
    ? t("shell.tool_off.in_volume", { name, volume: volume.name })
    : story === null || module === "m08_journey"
      ? t("shell.tool_off.in_library", { name })
      : t("shell.tool_off.in_story", { name });
  return dependent === undefined
    ? off
    : t("shell.tool_off.needs", { name: nameOf(dependent), root: name, off });
}

// Nơi bật: đúng dòng, đúng phạm vi ở Bộ công cụ; công tắc của cả Thư viện thì ở Cài đặt.
export function toolOffHref({ module, story, volume }: ToolOff): string {
  const setting = LIBRARY_SETTINGS[module];
  if (setting !== undefined && (story === null || module === "m08_journey"))
    return `#/settings/tools?setting=${setting}`;
  const query = new URLSearchParams(
    story === null ? { scope: "new-story" } : { story },
  );
  if (volume) query.set("scope", volume.id);
  query.set("focus", module);
  return `#/p/toolset?${query.toString()}`;
}

// Quyển tắt riêng hay cả Truyện tắt. Đọc lỗi thì nói về Truyện.
export async function volumeTurnedOff(
  features: Pick<ScopeFeatures, "isEnabled">,
  story: StoryId,
  volume: VolumeId | null,
  feature: string,
): Promise<boolean> {
  if (volume === null) return false;
  const on = (target: Parameters<ScopeFeatures["isEnabled"]>[0]) =>
    features.isEnabled(target, feature).catch(() => false);
  return (
    (await on({ kind: "story", id: story })) &&
    !(await on({ kind: "volume", id: volume }))
  );
}
