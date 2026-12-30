// Chữ của trang Ý tưởng dùng ở danh sách và cột chi tiết (phiếu P-B68).
import { t } from "../../i18n/translate";
import type { IdeaUseSummary } from "../../types/gen/IdeaUseSummary";
import { USE_CODES, type Idea, type IdeaScope, type UseCode } from "./ideas";

export const useLabel = (code: UseCode): string => t(`ideas.use.${code}`);

export const lifecycleLabel = (idea: Idea): string =>
  t(`ideas.lifecycle.${idea.archived ? "archived" : idea.lifecycle_code}`);

export const scopeLabel = (
  scopes: readonly IdeaScope[],
  scopeId: string,
): string => scopes.find((scope) => scope.id === scopeId)?.label ?? "";

// Cột «Tag · phạm vi» của bảng.
export const tagLine = (idea: Idea, scopes: readonly IdeaScope[]): string =>
  [...idea.tags.map((tag) => tag.name), scopeLabel(scopes, idea.scope_id)].join(
    " · ",
  );

// Số lượt dùng theo loại của một dòng đọc từ kho.
export const useSummaryLine = (counts: IdeaUseSummary): string =>
  USE_CODES.filter((code) => counts[code])
    .map((code) =>
      t("ideas.live.uses", { kind: useLabel(code), count: counts[code] }),
    )
    .join(" · ") || t("ideas.use.none");

// Cột «Vòng đời · nơi dùng»: một nơi thì ghi trạng thái, nhiều nơi thì ghi số.
export function useLine({ uses }: Idea): string {
  if (uses.length === 0) return t("ideas.use.none");
  if (uses.length === 1) return useLabel(uses[0].use_code);
  return t("ideas.use.count", { count: uses.length });
}
