import { t } from "../lib/i18n/translate";

export { t };

// Chữ báo lỗi theo mã `loi.toml`; mã chưa có chữ riêng dùng câu chung của màn hình thử.
export function errorMessage(code: string): string {
  const key = `loi.${code}`;
  const message = t(key);
  return message === key ? t("shell.vault_status.unexpected_error") : message;
}
