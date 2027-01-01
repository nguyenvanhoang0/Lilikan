// Gửi một lượt ghi của cột Kiểm tra, có hạn chờ (phiếu P-F79): lõi im lặng thì thành lỗi thử lại được, thay vì giữ
// mãi mọi lựa chọn phía sau.
import { ERROR_CODE, ERROR_RETRY } from "../../types/gen/codes";
import type { AppError } from "../../types/gen/AppError";
import { TIMED_OUT, withDeadline } from "../../workspace/autosave";

export async function answered<T>(attempt: Promise<T>): Promise<T> {
  const result = await withDeadline(attempt);
  if (result === TIMED_OUT)
    // eslint-disable-next-line @typescript-eslint/only-throw-error -- Quá hạn đi chung nhánh lỗi với AppError.
    throw {
      code: ERROR_CODE["op.timeout"],
      retry: ERROR_RETRY["op.timeout"],
      detail: "writing check write gave no result in time",
      fields: null,
    } satisfies AppError;
  return result;
}
