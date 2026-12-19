import { t } from "../../i18n/translate";
import messages from "../../i18n/vi.json";
import type { AppError } from "../../types/gen/AppError";
import { isAppError } from "../../bridge/backup-commands";

export const BACKUP_MARK = {
  up_to_date: "✓",
  pending: "…",
  running: "↻",
  failed: "!",
} as const;

export function backupDate(utcMs: number): string {
  const date = new Date(utcMs);
  const clock = date.toLocaleTimeString("vi-VN", {
    hour: "2-digit",
    minute: "2-digit",
    hourCycle: "h23",
  });
  const day = date.toLocaleDateString("vi-VN", {
    day: "2-digit",
    month: "2-digit",
    year: "numeric",
  });
  return t("settings.backup.date", { clock, day });
}

export function asAppError(reason: unknown): AppError {
  if (isAppError(reason)) return reason;
  return { code: "internal.bug", retry: false, detail: null, fields: null };
}

export type BackupErrorAction = "close" | "choose" | "retry" | "review";

function backupReason(error: AppError): string | undefined {
  const fieldReason = error.fields?.find(({ reason_key }) =>
    Object.hasOwn(messages, `loi.${error.code}.${reason_key}`),
  )?.reason_key;
  if (fieldReason !== undefined || error.detail === null) return fieldReason;

  // P-A23 đưa lý do lỗi tệp vào JSON trong detail. Chỉ nhận các cặp đã có trong hợp đồng.
  try {
    const detail: unknown = JSON.parse(error.detail);
    if (typeof detail === "object" && detail !== null && "reason" in detail) {
      if (error.code === "io.unreadable" && detail.reason === "target_lost")
        return detail.reason;
      if (error.code === "op.timeout" && detail.reason === "share_violation")
        return detail.reason;
    }
  } catch {
    // Detail có thể chỉ là chữ chẩn đoán. Khi đó dùng câu của mã mẹ.
  }
}

export function unansweredSubmission(error: AppError): boolean {
  return (
    error.code === "op.timeout" && backupReason(error) !== "share_violation"
  );
}

export function backupError(error: AppError, restoring = false) {
  const base = `loi.${error.code}`;
  const reason = backupReason(error);
  const message = t(reason === undefined ? base : `${base}.${reason}`);
  if (error.code === "op.timeout")
    return {
      message,
      action: "retry",
      label: t("settings.backup.retry"),
    } as const;
  if (error.code === "op.cancelled")
    return {
      message,
      action: "retry",
      label: t("settings.job.restart"),
    } as const;
  if (error.code === "conflict.state")
    return {
      message,
      action: "review",
      label: t("settings.restore.review_again"),
    } as const;
  if (reason === "synced_destination")
    return {
      message,
      action: "choose",
      label: t("settings.backup.choose_local"),
    } as const;
  if (reason === "target_lost")
    return {
      message,
      action: "choose",
      label: t("settings.backup.choose_again"),
    } as const;
  if (
    reason === "path_rejected" ||
    error.code === "io.permission" ||
    error.code === "vault.id_mismatch"
  ) {
    return {
      message,
      action: "choose",
      label: t("settings.backup.choose_other"),
    } as const;
  }
  if (error.code === "io.disk_full")
    return {
      message,
      action: "choose",
      label: t("settings.backup.change_destination"),
    } as const;
  if (restoring && error.code === "io.unreadable")
    return {
      message,
      action: "review",
      label: t("settings.restore.choose_other"),
    } as const;
  return {
    message,
    action: "close",
    label: t("settings.common.close"),
  } as const;
}

export function middlePath(path: string): string {
  // Bảo toàn cụm chữ tổ hợp khi rút phần giữa; thuộc tính title giữ đường dẫn đầy đủ.
  const segments = [
    ...new Intl.Segmenter("vi", { granularity: "grapheme" }).segment(path),
  ].map(({ segment }) => segment);
  const side = 18;
  return segments.length <= 2 * side + 1
    ? path
    : `${segments.slice(0, side).join("")}…${segments.slice(-side).join("")}`;
}
