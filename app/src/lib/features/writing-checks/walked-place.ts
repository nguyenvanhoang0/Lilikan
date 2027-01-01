// Nơi mà lượt đi đang sửa, khi một từ lặp ở nhiều nơi (phiếu P-G95): mọi nơi dùng chung một khóa dòng, nên phải biết
// dòng bộ tính vừa trả về còn nói tới nơi đang sửa hay đã sang nơi khác.
import type { TextRange } from "./tokens";

export interface PlaceRow {
  // Vắng ở dòng không chia nơi.
  readonly ranges?: readonly TextRange[];
  readonly others?: number;
}

export class WalkedPlace {
  #ranges: readonly TextRange[] | undefined;

  start({ ranges }: PlaceRow): void {
    this.#ranges = ranges;
  }

  // `marked` là các chỗ còn tô. Kết quả tính chậm hơn chữ trên trang một nhịp, nên khi vị trí chưa khớp thì coi như
  // dòng đã sang nơi khác: nơi gọi giữ dòng cũ, cũng chính là dòng đó.
  sees({ ranges }: PlaceRow, marked: readonly TextRange[]): boolean {
    return (
      !ranges ||
      ranges.some((range) =>
        marked.some(
          ({ paragraphId, start }) =>
            paragraphId === range.paragraphId && start === range.start,
        ),
      )
    );
  }

  // Số nơi còn lại khi nơi đang sửa vừa xong. Bộ tính chưa chạy lại thì dòng vẫn là của nơi vừa xong.
  left({ ranges, others = 0 }: PlaceRow): number {
    return !ranges || ranges === this.#ranges ? others : others + 1;
  }
}
