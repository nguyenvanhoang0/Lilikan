// Phần chung của các lượt ghi ý: hạn chờ, câu lỗi (P-E60, P-E29); luật «còn có thể đã vào kho» ở `bridge/` (P-F11, P-C43).
import { isAppError } from "../bridge/gen/commands";
import { t } from "../i18n/translate";
import type { AppError } from "../types/gen/AppError";
import { ERROR_CODE, ERROR_RETRY } from "../types/gen/codes";
import { TIMED_OUT, withDeadline } from "./autosave";

export { mayBeWritten } from "../bridge/pending-op";

export function message(error: unknown): string {
  return t(isAppError(error) ? `loi.${error.code}` : "loi.internal.bug");
}

// Lõi không trả lời trong hạn chờ thì thành `op.timeout`: có câu lỗi, giữ yêu cầu cũ để gửi lại cùng `op_id` (P-E60).
export async function answered<T>(attempt: Promise<T>): Promise<T> {
  const result = await withDeadline(attempt);
  if (result !== TIMED_OUT) return result;
  // eslint-disable-next-line @typescript-eslint/only-throw-error -- AppError của lõi là đối tượng thường.
  throw {
    code: ERROR_CODE["op.timeout"],
    retry: ERROR_RETRY["op.timeout"],
    detail: "idea write gave no result in time",
    fields: null,
  } satisfies AppError;
}
