// Chữ của trang Ý tưởng dùng ở danh sách và cột chi tiết (phiếu P-B68).
import { t } from "../../i18n/translate";
import type { IdeaSummary } from "../../types/gen/IdeaSummary";
import type { IdeaUseSummary } from "../../types/gen/IdeaUseSummary";
import { USE_CODES, type Idea, type IdeaScope, type UseCode } from "./ideas";

// Như `DISPLAY_TITLE_LENGTH` của lõi (`m01_idea/ideas.rs`).
const DISPLAY_TITLE_LENGTH = 80;

export const useLabel = (code: UseCode): string => t(`ideas.use.${code}`);

export const lifecycleLabel = (idea: Idea): string =>
  t(`ideas.lifecycle.${idea.archived ? "archived" : idea.lifecycle_code}`);

export const scopeLabel = (
  scopes: readonly IdeaScope[],
  scopeId: string,
): string => scopes.find((scope) => scope.id === scopeId)?.label ?? "";

// Truyện chưa đặt tên vẫn phải có chữ để chọn và để nhắc tới trong câu (phiếu P-F45, hàng 22b).
export const storyName = (title: string): string =>
  title || t("library.story.untitled");

// Tên hiện và phần chữ còn lại của một ý: chưa đặt tên thì lấy dòng đầu có chữ làm tên.
export function ideaLines({ title, body }: Pick<Idea, "title" | "body">): {
  title: string;
  rest: string;
} {
  if (title) return { title, rest: body.trim() };
  const { first, rest } = firstAndRest(body);
  return { title: first, rest };
}

function firstAndRest(text: string): { first: string; rest: string } {
  const [first = "", ...rest] = text.trimStart().split("\n");
  return { first: first.trimEnd(), rest: rest.join("\n").trim() };
}

// Tên và phần chữ còn lại của một dòng danh sách (phiếu P-F45, hàng 5). Ý chưa đặt tên thì lõi lấy dòng đầu làm tên và
// cắt ở 80 cụm tự vị, nên phần chữ bắt đầu từ dòng sau để không in hai lần.
export function summaryLines({
  display_title,
  excerpt,
}: Pick<IdeaSummary, "display_title" | "excerpt">): {
  title: string;
  rest: string;
} {
  const { first, rest } = firstAndRest(excerpt);
  const cut = Array.from(display_title).length >= DISPLAY_TITLE_LENGTH;
  const named =
    display_title.trim() !== "" &&
    first !== display_title.trim() &&
    !(cut && first.startsWith(display_title));
  return named
    ? { title: display_title, rest: excerpt.trim() }
    : { title: first, rest };
}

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
