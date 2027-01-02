import { unsupportedParts } from "../../bridge/unsupported-parts";
import { t } from "../../i18n/translate";
import messages from "../../i18n/vi.json";
import type { AppError } from "../../types/gen/AppError";
import type { JournalRestore } from "../../types/gen/JournalRestore";
import {
  isAppError,
  type BackupGeneration,
} from "../../bridge/backup-commands";

export interface RestoredVault {
  folder: string;
  // `null` khi lượt phục hồi do bản app cũ làm: chưa biết nhật ký có về không.
  journal: JournalRestore | null;
}

// Tình trạng nhật ký của một thế hệ. Năm chỉ ghi khi khác năm của chính bản sao lưu.
export function journalState({
  journal,
  published_utc_ms,
}: Pick<BackupGeneration, "journal" | "published_utc_ms">): string {
  if (journal.status !== "present")
    return t(`settings.restore.journal_${journal.status}`);
  const through = new Date(journal.through_utc_ms);
  const day = through.toLocaleDateString("vi-VN", {
    day: "2-digit",
    month: "2-digit",
    year: "numeric",
  });
  const sameYear =
    through.getFullYear() === new Date(published_utc_ms).getFullYear();
  return t("settings.restore.journal_through", {
    // Bỏ năm bằng cách cắt chuỗi: vi-VN viết ngày tháng không năm thành «15-01».
    day: sameYear ? day.slice(0, "dd/mm".length) : day,
    clock: through.toLocaleTimeString("vi-VN", {
      hour: "2-digit",
      minute: "2-digit",
      hourCycle: "h23",
    }),
  });
}

export function journalResult(journal: JournalRestore | null): string | null {
  return journal === null
    ? null
    : t(`settings.restore.journal_result_${journal}`);
}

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

// `rescan`: chọn thư mục khác có bản sao lưu, rồi đọc danh sách mới (phiếu P-F88, ca 1).
export type BackupErrorAction =
  "close" | "choose" | "retry" | "review" | "rescan";

function unreadableMessage(error: AppError): {
  message: string;
  closeOnly: boolean;
} | null {
  const labels = unsupportedParts(error);
  if (labels === null) return null;
  return {
    closeOnly: true,
    message:
      labels.length > 0
        ? t("loi.io.unreadable.missing_codec", { module: labels.join(", ") })
        : t("loi.io.unreadable"),
  };
}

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

// Trạng thái lỗi trên dải trạng thái: chỉ ba lỗi có lý do ngắn đã chốt (phiếu P-E16), lỗi khác không đoán.
export function failedState(error: AppError | undefined): string {
  if (error?.code === "io.disk_full")
    return t("settings.backup.state.failed.disk_full");
  if (error?.code === "io.permission")
    return t("settings.backup.state.failed.permission");
  if (error?.code === "io.unreadable" && backupReason(error) === "target_lost")
    return t("settings.backup.state.failed.target_lost");
  return t("settings.backup.state.failed");
}

// Thư mục trùng, nằm trong hay bao ngoài thư mục của một kho đã có trên máy.
export function folderInUse(error: AppError): boolean {
  return (
    error.code === "conflict.state" && backupReason(error) === "folder_in_use"
  );
}

export function backupError(error: AppError) {
  const specialUnreadable = unreadableMessage(error);
  if (specialUnreadable !== null) {
    return {
      message: specialUnreadable.message,
      action: "close",
      label: t("settings.common.close"),
    } as const;
  }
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
  if (
    reason === "no_backup" ||
    reason === "folder_not_empty" ||
    reason === "folder_in_use"
  )
    return {
      message,
      action: "choose",
      label: t("settings.backup.choose_other"),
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
  if (error.code === "io.unreadable" || error.code === "io.legacy_encoding")
    return {
      message,
      action: "choose",
      label: t("settings.restore.choose_other"),
    } as const;
  return {
    message,
    action: "close",
    label: t("settings.common.close"),
  } as const;
}

// Chính gói không đọc được. Lỗi có lý do riêng (mất nơi đặt kho, thiếu mô-đun…) thì gói vẫn lành.
export function brokenPackage(error: AppError | null): boolean {
  return (
    error?.code === "io.unreadable" &&
    unreadableMessage(error) === null &&
    backupReason(error) === undefined
  );
}

// Lỗi của lượt phục hồi: gói hỏng thì đổi sang bản khác trong danh sách; hết bản chưa thử (`hasOther`) thì tìm ở
// thư mục khác (phiếu P-F88, ca 1).
export function restoreError(error: AppError, hasOther: boolean) {
  if (!brokenPackage(error)) return backupError(error);
  const message = t("settings.restore.unreadable");
  return hasOther
    ? ({
        message,
        action: "review",
        label: t("settings.restore.choose_generation"),
      } as const)
    : ({
        message,
        action: "rescan",
        label: t("settings.backup.choose_other"),
      } as const);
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
