// Dòng của bảng độ phủ sao lưu, và những dòng nào hiện trước khi có nhiều Truyện (phiếu P-F42, Phần 2 hàng 7).
import {
  scopeKey,
  type BackupListing,
  type BackupScope,
} from "../../bridge/backup-commands";

export interface ScopeRow {
  scope: BackupScope;
  title: string;
  listing: BackupListing;
}

// Phiếu chốt: tối đa năm Truyện khi chưa bấm «Xem cả».
export const STORIES_SHOWN = 5;

const ATTENTION: Partial<Record<BackupListing["state"], number>> = {
  failed: 1,
  running: 2,
  pending: 3,
};

// Toàn Thư viện, rồi các Truyện đang lỗi, đang chạy hay chờ. `kept` là dòng tác giả vừa bấm: giữ lại cả khi đã xong,
// để nút đang có con trỏ không biến mất.
export function rowsInShort(
  rows: readonly ScopeRow[],
  kept: string | null,
): readonly ScopeRow[] {
  const [library, ...stories] = rows;
  if (library === undefined || stories.length <= STORIES_SHOWN) return rows;
  const rank = (row: ScopeRow) =>
    scopeKey(row.scope) === kept ? 0 : ATTENTION[row.listing.state];
  const chosen = new Set(
    stories
      .filter((row) => rank(row) !== undefined)
      .sort((left, right) => (rank(left) ?? 0) - (rank(right) ?? 0))
      .slice(0, STORIES_SHOWN),
  );
  return [library, ...stories.filter((row) => chosen.has(row))];
}
