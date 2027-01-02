// Chữ về phần viết sau bản sao lưu cả kho, dùng ở hộp Phục hồi (phiếu P-G72).
import type { LaterOutcome } from "../../bridge/backup-commands";
import { t } from "../../i18n/translate";
import { ERROR_CODE } from "../../types/gen/codes";
import { backupError } from "./backup-text";

type Skipped = LaterOutcome["skipped"][number];

// «2 Truyện», «1 bản thảo độc lập», hoặc cả hai.
export function laterParts(stories: number, items: number): string {
  const story = t("settings.restore.later.stories", { count: stories });
  const item = t("settings.restore.later.items", { count: items });
  if (items === 0) return story;
  if (stories === 0) return item;
  return t("settings.restore.later.both", { stories: story, items: item });
}

export function takenParts(merged: LaterOutcome["merged"]): string {
  const stories = merged.filter(({ scope }) => scope.kind === "story").length;
  return laterParts(stories, merged.length - stories);
}

// Mục không có trong kho mới, hoặc chưa đặt tên, thì không có tên để gọi.
export function laterName({
  scope,
  title,
}: Pick<Skipped, "scope" | "title">): string {
  if (title !== null) return t("settings.restore.later.named", { title });
  return t(
    scope.kind === "story"
      ? "settings.restore.later.some_story"
      : "settings.restore.later.some_item",
  );
}

export function skippedReason({ error_code }: Skipped): string {
  // Câu chung của mã này nói về kho; ở đây chỉ gói mới là không ghép được.
  if (error_code === ERROR_CODE["db.integrity"])
    return t("settings.restore.later.mismatch");
  return backupError({
    code: error_code,
    retry: false,
    detail: null,
    fields: null,
  }).message;
}
