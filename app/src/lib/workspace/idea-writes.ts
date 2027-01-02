// Câu lỗi chung của các lượt ghi ý (P-E29); luật «còn có thể đã vào kho» và hạn chờ ở `bridge/` (P-F11, P-C43, P-F77).
import { isAppError } from "../bridge/gen/commands";
import { t } from "../i18n/translate";

export { answered } from "../bridge/deadline";
export { mayBeWritten } from "../bridge/pending-op";

export function message(error: unknown): string {
  return t(isAppError(error) ? `loi.${error.code}` : "loi.internal.bug");
}
