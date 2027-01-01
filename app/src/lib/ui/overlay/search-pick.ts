// Phím ở ô tìm của hộp chọn một dòng rồi bấm nút chính (phiếu P-F45, hàng 9c): ↓ vào danh sách, Enter chọn dòng đầu,
// Enter lần nữa là nút chính. Dùng chung cho hộp chọn Truyện và hộp «Gắn nơi dùng».
import { isComposing } from "./keyboard";

interface Steps {
  // Đưa focus vào dòng đầu chọn được.
  enter: () => void;
  // Chọn dòng đầu chọn được; `false` khi không có dòng nào.
  pick: () => boolean;
  submit: () => void;
}

export class SearchPick {
  // Dòng đang chọn là do Enter ở chính chữ tìm này, không phải dòng chọn từ trước còn khớp chữ mới.
  #picked = false;

  reset(): void {
    this.#picked = false;
  }

  onkeydown(event: KeyboardEvent, { enter, pick, submit }: Steps): void {
    // Đang ghép Telex, VNI thì phím thuộc bộ gõ.
    if (isComposing(event)) return;
    if (event.key === "ArrowDown") {
      event.preventDefault();
      enter();
    } else if (event.key === "Enter") {
      event.preventDefault();
      if (event.repeat) return;
      if (this.#picked) submit();
      else this.#picked = pick();
    }
  }
}
