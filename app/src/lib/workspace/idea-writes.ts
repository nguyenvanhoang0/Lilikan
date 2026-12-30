// Phần chung của các lượt ghi ý: hạn chờ, câu lỗi, và khi nào một lượt còn có thể đã vào kho (P-E60, P-E29, P-F11).
import { isAppError } from "../bridge/gen/commands";
import { t } from "../i18n/translate";
import type { AppError } from "../types/gen/AppError";
import { ERROR_CODE, ERROR_RETRY } from "../types/gen/codes";
import { TIMED_OUT, withDeadline } from "./autosave";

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

// Sau lỗi này, yêu cầu có thể đã vào kho không. `before`: lượt trước của chính yêu cầu ấy đã mất phản hồi; kho bận ở
// lượt gửi lại không nói gì về lượt trước. Chỉ lỗi do nội dung hay mốc của yêu cầu mới chứng minh nó chưa từng ghi.
export function mayBeWritten(error: unknown, before: boolean): boolean {
  if (!isAppError(error)) return true;
  if (error.code === "op.timeout" || error.code === "internal.bug") return true;
  return before && !/^(input|conflict)\./.test(error.code);
}
