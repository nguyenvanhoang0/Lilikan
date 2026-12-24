// Chữ của ý tưởng dùng ở nhiều màn (phiếu P-B69).
import { t } from "../../i18n/translate";
import type { Idea, IdeaUse, Lifecycle, UseCode } from "./ideas";

export const lifecycleLabel = (code: Lifecycle): string =>
  t(`idea_capture.lifecycle.${code}`);

export const useLabel = (code: UseCode): string =>
  t(`idea_capture.use.${code}`);

export function usesLine(uses: readonly IdeaUse[]): string {
  if (uses.length === 0) return t("idea_capture.use.none");
  return uses
    .map((use) => `${use.target_label} · ${useLabel(use.use_code)}`)
    .join("; ");
}

// Dòng phụ của thẻ ở bảng: vòng đời, thẻ, cách dùng ở nơi đang viết (không có thì ở nơi đầu tiên).
export function cardLine(idea: Idea, targetId: string): string {
  const use =
    idea.uses.find((item) => item.target_id === targetId) ?? idea.uses[0];
  return [
    lifecycleLabel(idea.lifecycle_code),
    ...idea.tags.map((tag) => tag.name),
    ...(use ? [useLabel(use.use_code)] : []),
  ].join(" · ");
}
