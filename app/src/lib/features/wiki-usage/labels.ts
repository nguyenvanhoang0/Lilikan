// Câu ghép từ nhiều phần của màn hồ sơ đang dùng (phiếu P-B67).
import { t } from "../../i18n/translate";
import {
  USAGE_KINDS,
  placesOf,
  type MergeCandidate,
  type UsageProfile,
} from "./usage";

export function aliasList(aliases: readonly string[]): string {
  return aliases.join(", ");
}

export function profileCrumb(profile: UsageProfile): string {
  return t("wiki_usage.crumb.profile", {
    story: profile.story_title,
    name: profile.title,
  });
}

// «3 bí danh, 7 liên kết, 2 quan hệ»; bỏ phần bằng 0.
export function mergeMoves(candidate: MergeCandidate): string {
  const parts = [
    { key: "alias", count: candidate.aliases.length },
    ...USAGE_KINDS.map((kind) => ({
      key: kind,
      count: placesOf(candidate.usage, kind).length,
    })),
  ];
  return parts
    .filter(({ count }) => count > 0)
    .map(({ key, count }) => t(`wiki_usage.merge.move_${key}`, { count }))
    .join(", ");
}
