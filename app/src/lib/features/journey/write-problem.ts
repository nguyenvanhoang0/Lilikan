// Lượt ghi bị lỗi, để báo ngay dưới ô hay ở đúng hàng (phiếu P-F49, ca 14).
import { isAppError } from "../../bridge/gen/commands";
import { t } from "../../i18n/translate";

export interface WriteProblem {
  // Câu đã dịch.
  readonly message: string;
  // Chưa biết lõi đã ghi hay chưa, hoặc thử lại đúng lượt đó là đủ: giữ nguyên điều đã gửi cho tới khi thử lại hay bỏ.
  readonly pending: boolean;
}

export function writeProblem(error: unknown): WriteProblem {
  // Cầu IPC cũng trả `internal.bug` khi mất phản hồi sau khi đã ghi.
  return isAppError(error)
    ? {
        message: t("loi." + error.code),
        pending: error.retry || error.code === "internal.bug",
      }
    : { message: t("loi.internal.bug"), pending: true };
}
