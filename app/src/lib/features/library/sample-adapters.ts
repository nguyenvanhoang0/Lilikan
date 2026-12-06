// Chọn adapter mẫu cho vỏ app (phiếu P-B03). P-B05 thay bằng adapter thật cùng kiểu `LibraryAdapter`.
// Khi chạy dev, `?sample=empty` và `?sample=error` dựng trạng thái rỗng và lỗi để kiểm và chụp màn hình;
// `&code=<mã loi.toml>` chọn mã lỗi, mã ngoài danh mục giữ lỗi mẫu `db.busy`.
import type { AppError } from "../../types/gen/AppError";
import { ERROR_CODE, ERROR_RETRY } from "../../types/gen/codes";
import {
  EMPTY_SAMPLE_LIBRARY,
  SAMPLE_LIBRARY,
  type LibraryAdapter,
} from "../../samples";

type ErrorCode = keyof typeof ERROR_CODE;

// Lỗi mẫu mặc định có `retry`, để trạng thái lỗi hiện cả nút Thử lại.
const SAMPLE_LOAD_ERROR_CODE: ErrorCode = "db.busy";

function isErrorCode(code: string | null): code is ErrorCode {
  return code !== null && Object.hasOwn(ERROR_CODE, code);
}

// Adapter luôn trả lỗi `code`, với `retry` đúng danh mục (MHT-03); cùng kiểu với adapter mẫu.
export function failingSampleLibrary(code: ErrorCode): LibraryAdapter {
  const error: AppError = {
    code: ERROR_CODE[code],
    retry: ERROR_RETRY[code],
    detail: null,
    fields: null,
  };
  function rejected(): Promise<never> {
    // eslint-disable-next-line @typescript-eslint/prefer-promise-reject-errors -- Bridge IPC trả lỗi theo AppError.
    return Promise.reject(structuredClone(error));
  }
  return { listShelf: rejected, getStory: rejected, listChapters: rejected };
}

export function sampleLibraryFor(search: string): LibraryAdapter {
  if (!import.meta.env.DEV) return SAMPLE_LIBRARY;
  const params = new URLSearchParams(search);
  switch (params.get("sample")) {
    case "empty":
      return EMPTY_SAMPLE_LIBRARY;
    case "error": {
      const code = params.get("code");
      return failingSampleLibrary(
        isErrorCode(code) ? code : SAMPLE_LOAD_ERROR_CODE,
      );
    }
    default:
      return SAMPLE_LIBRARY;
  }
}
