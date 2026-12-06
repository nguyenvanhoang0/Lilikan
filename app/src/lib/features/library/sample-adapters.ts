// Chọn adapter mẫu cho vỏ app (phiếu P-B03). P-B05 thay bằng adapter thật cùng kiểu `LibraryAdapter`.
// Khi chạy dev, `?sample=empty` và `?sample=error` dựng trạng thái rỗng và lỗi để kiểm và chụp màn hình.
import type { AppError } from "../../types/gen/AppError";
import { ERROR_CODE, ERROR_RETRY } from "../../types/gen/codes";
import {
  EMPTY_SAMPLE_LIBRARY,
  SAMPLE_LIBRARY,
  type LibraryAdapter,
} from "../../samples";

// Lỗi mẫu có `retry`, để trạng thái lỗi hiện cả nút Thử lại.
const SAMPLE_LOAD_ERROR: AppError = {
  code: ERROR_CODE["db.busy"],
  retry: ERROR_RETRY["db.busy"],
  detail: null,
  fields: null,
};

function rejected(): Promise<never> {
  // eslint-disable-next-line @typescript-eslint/prefer-promise-reject-errors -- Bridge IPC trả lỗi theo AppError.
  return Promise.reject(structuredClone(SAMPLE_LOAD_ERROR));
}

// Adapter luôn trả lỗi, cùng kiểu với adapter mẫu.
export const FAILING_SAMPLE_LIBRARY: LibraryAdapter = {
  listShelf: rejected,
  getStory: rejected,
  listChapters: rejected,
};

export function sampleLibraryFor(search: string): LibraryAdapter {
  if (!import.meta.env.DEV) return SAMPLE_LIBRARY;
  switch (new URLSearchParams(search).get("sample")) {
    case "empty":
      return EMPTY_SAMPLE_LIBRARY;
    case "error":
      return FAILING_SAMPLE_LIBRARY;
    default:
      return SAMPLE_LIBRARY;
  }
}
