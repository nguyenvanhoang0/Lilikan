// Các cách dịch của một hồ sơ trong mọi bảng thuật ngữ của Truyện (phiếu P-F76 Phần 2).
import type { TermTable } from "../../bridge/story-terms";
import type { TrTermPair } from "../../types/gen/TrTermPair";
import type { TrTermRow } from "../../types/gen/TrTermRow";
import type { TrTermStatus } from "../../types/gen/TrTermStatus";

export interface LanguageName {
  readonly pair: TrTermPair;
  readonly term: TrTermRow;
}

const ORDER: Readonly<Record<TrTermStatus, number>> = {
  approved: 0,
  pending: 1,
  rejected: 2,
};

// Theo thứ tự cặp ngôn ngữ của lõi; trong một cặp thì Đã duyệt đứng trước. `profile` trống khi Wiki tắt, lúc đó chỉ
// còn ID đang lưu.
export function languageNames(
  tables: readonly TermTable[],
  profileId: string,
): LanguageName[] {
  return tables.flatMap(({ pair, terms }) =>
    terms
      .filter(
        ({ profile, profile_id }) =>
          (profile?.profile_id ?? profile_id) === profileId,
      )
      .map((term) => ({ pair, term }))
      .sort((a, b) => ORDER[a.term.status] - ORDER[b.term.status]),
  );
}
