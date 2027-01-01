// Thang bậc của tab Quan hệ (phiếu P-E64), tên trường theo `m03_rel/ranks`. Bậc tại mốc là phần tính sẵn.
import type { Bound } from "./relations";

export interface RankSystem {
  readonly system_id: string;
  readonly name: string;
  // Mã loại hồ sơ mà hệ áp cho.
  readonly applies_to: string;
  // Từ bậc thấp lên bậc cao.
  readonly ranks: readonly {
    readonly rank_id: string;
    readonly name: string;
  }[];
}

export interface RankHolding {
  readonly holding_id: string;
  readonly system_id: string;
  // `null` là thôi giữ bậc.
  readonly rank_id: string | null;
  readonly holder_id: string;
  readonly from: Bound;
}

export interface RankAt {
  readonly system_id: string;
  readonly holder_id: string;
  readonly rank_id: string | null;
}

export interface RankTable {
  readonly systems: readonly RankSystem[];
  // Theo thứ tự kể.
  readonly history: readonly RankHolding[];
  // Khóa là ID Chương hoặc cảnh.
  readonly at: ReadonlyMap<string, readonly RankAt[]>;
}
