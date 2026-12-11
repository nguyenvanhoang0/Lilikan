// Theo dõi yêu cầu đóng cửa sổ cho dải khung (P-B23, A19 mục 1 và hình 2e). Cổng kết phiên chạy quá
// `[cua_so] hien_dang_luu_khi_dong` thì dải hiện "Đang lưu trước khi đóng…"; đóng bị hủy (lưu lỗi, hộp hỏi
// bỏ phần chưa lưu) thì chữ ẩn ngay. Đóng xong thì giữ chữ tới khi adapter hủy cửa sổ.
import { PARAMS } from "../lib/types/gen/params";

let saving = false;
let timer: ReturnType<typeof setTimeout> | undefined;
const listeners = new Set<(saving: boolean) => void>();

function setSaving(value: boolean): void {
  if (saving === value) return;
  saving = value;
  for (const listener of listeners) listener(value);
}

function stop(): void {
  clearTimeout(timer);
  timer = undefined;
  setSaving(false);
}

// Báo trạng thái "đang lưu trước khi đóng" lúc đầu và mỗi lần đổi. Trả hàm gỡ.
export function watchSavingBeforeClose(
  onChange: (saving: boolean) => void,
): () => void {
  listeners.add(onChange);
  onChange(saving);
  return () => {
    listeners.delete(onChange);
  };
}

// Bọc đường đóng của cổng kết phiên. Yêu cầu chồng lên nhau (Alt+F4 rồi bấm Đóng) không đếm lại từ đầu.
export function trackClose(
  request: () => Promise<boolean>,
): () => Promise<boolean> {
  return async () => {
    timer ??= setTimeout(
      () => setSaving(true),
      PARAMS.cua_so.hien_dang_luu_khi_dong,
    );
    try {
      const closed = await request();
      if (closed) {
        clearTimeout(timer);
        timer = undefined;
      } else {
        stop();
      }
      return closed;
    } catch (error) {
      stop();
      throw error;
    }
  };
}
