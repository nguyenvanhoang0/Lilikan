// Hạn chờ một lệnh (phiếu P-E60, P-F77): lõi im lặng thì thành lỗi `op.timeout`, có câu lỗi và gửi lại được cùng `op_id`.
// Mọi màn dùng chung chỗ này.
import type * as commands from "./gen/commands";
import type { AppError } from "../types/gen/AppError";
import { ERROR_CODE, ERROR_RETRY } from "../types/gen/codes";
import { PARAMS } from "../types/gen/params";

// Tên lệnh để ghi vào chẩn đoán. «pending write» là chỗ gửi chung, không biết lệnh nào đang chạy.
type Subject = Exclude<keyof typeof commands, "isAppError"> | "pending write";

// Kết quả của lượt chờ quá hạn, để phân biệt với lỗi do lõi trả.
export const TIMED_OUT = Symbol("timed out");

// Chờ kết quả của một lượt tối đa `cho_ket_qua_toi_da`. Phản hồi muộn bị bỏ qua; lõi chống trùng theo `op_id`.
export function withDeadline<T>(
  attempt: Promise<T>,
): Promise<T | typeof TIMED_OUT> {
  let timer: ReturnType<typeof setTimeout> | null = null;
  const deadline = new Promise<typeof TIMED_OUT>((resolve) => {
    timer = setTimeout(() => {
      resolve(TIMED_OUT);
    }, PARAMS.luu.cho_ket_qua_toi_da);
  });
  return Promise.race([attempt, deadline]).finally(() => {
    if (timer !== null) clearTimeout(timer);
  });
}

const timeoutError = (subject: Subject): AppError => ({
  code: ERROR_CODE["op.timeout"],
  retry: ERROR_RETRY["op.timeout"],
  detail: `${subject} gave no result in time`,
  fields: null,
});

// Chờ lệnh trả lời; quá hạn thì ném `op.timeout` ghi tên lệnh đó.
export async function answered<T>(
  subject: Subject,
  attempt: Promise<T>,
): Promise<T> {
  const result = await withDeadline(attempt);
  // eslint-disable-next-line @typescript-eslint/only-throw-error -- Quá hạn đi chung nhánh lỗi với AppError.
  if (result === TIMED_OUT) throw timeoutError(subject);
  return result;
}
