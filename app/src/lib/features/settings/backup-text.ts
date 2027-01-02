import { t } from "../../i18n/translate";
import messages from "../../i18n/vi.json";
import type { AppError } from "../../types/gen/AppError";
import type { JournalRestore } from "../../types/gen/JournalRestore";
import type { VaultBackupUnreadable } from "../../types/gen/VaultBackupUnreadable";
import {
  isAppError,
  type BackupGeneration,
} from "../../bridge/backup-commands";

export interface RestoredVault {
  folder: string;
  // `null` khi lượt phục hồi do bản app cũ làm: chưa biết nhật ký có về không.
  journal: JournalRestore | null;
}

// Ngày của `date`, chỉ ghi năm khi khác năm của `beside`.
function shortDay(date: Date, beside: Date): string {
  const day = date.toLocaleDateString("vi-VN", {
    day: "2-digit",
    month: "2-digit",
    year: "numeric",
  });
  // Bỏ năm bằng cách cắt chuỗi: vi-VN viết ngày tháng không năm thành «15-01».
  return date.getFullYear() === beside.getFullYear()
    ? day.slice(0, "dd/mm".length)
    : day;
}

type OldBackupNote = "unchecked" | "damaged";
const NOTE_REASON: Record<OldBackupNote, VaultBackupUnreadable["reason"]> = {
  unchecked: "read_failed",
  damaged: "invalid",
};

function oldBackupNote(
  kind: OldBackupNote,
  unreadable: readonly VaultBackupUnreadable[],
  now: Date,
): string | null {
  const backups = unreadable
    .filter(({ reason }) => reason === NOTE_REASON[kind])
    .map(({ number, published_utc_ms }) =>
      published_utc_ms === null
        ? t("settings.backup.old_number", { number })
        : shortDay(new Date(published_utc_ms), now),
    );
  if (backups.length === 0) return null;
  return t(`settings.backup.${kind}_${backups.length === 1 ? "one" : "many"}`, {
    count: backups.length,
    backups: backups.join(", "),
  });
}

// Câu ở thanh trạng thái về các bản cũ chưa kiểm được; `null` khi không có. Bản hỏng chỉ nói ở Cài đặt (P-G59).
export function uncheckedNote(
  unreadable: readonly VaultBackupUnreadable[],
  now = new Date(),
): string | null {
  return oldBackupNote("unchecked", unreadable, now);
}

// Câu ở Cài đặt: bản cũ chưa kiểm được, rồi bản cũ bị hỏng; `null` khi không có bản nào.
export function oldBackupsNote(
  unreadable: readonly VaultBackupUnreadable[],
  now = new Date(),
): string | null {
  const notes = (["unchecked", "damaged"] as const)
    .map((kind) => oldBackupNote(kind, unreadable, now))
    .filter((note) => note !== null);
  return notes.length === 0 ? null : notes.join(" · ");
}

// Tình trạng nhật ký của một thế hệ. Năm chỉ ghi khi khác năm của chính bản sao lưu.
export function journalState({
  journal,
  published_utc_ms,
}: Pick<BackupGeneration, "journal" | "published_utc_ms">): string {
  if (journal.status !== "present")
    return t(`settings.restore.journal_${journal.status}`);
  const through = new Date(journal.through_utc_ms);
  return t("settings.restore.journal_through", {
    day: shortDay(through, new Date(published_utc_ms)),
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

// Giờ nếu là hôm nay, không thì ngày: cùng cách ghi với thanh trạng thái của Soạn thảo (P-F42).
export function backupDay(utcMs: number): { today: boolean; time: string } {
  const date = new Date(utcMs);
  const today = date.toDateString() === new Date().toDateString();
  return {
    today,
    time: today
      ? date.toLocaleTimeString("vi-VN", {
          hour: "2-digit",
          minute: "2-digit",
          hourCycle: "h23",
        })
      : date.toLocaleDateString("vi-VN", { day: "2-digit", month: "2-digit" }),
  };
}

export function asAppError(reason: unknown): AppError {
  if (isAppError(reason)) return reason;
  return { code: "internal.bug", retry: false, detail: null, fields: null };
}

// `rescan`: chọn thư mục khác có bản sao lưu, rồi đọc danh sách mới (phiếu P-F88, ca 1).
export type BackupErrorAction =
  "close" | "choose" | "retry" | "review" | "rescan";

// Ánh xạ tĩnh từ tên bảng sang chủ mô-đun theo docs/phat-trien/sqlite/so_chu_so_huu.toml.
const EXACT_TABLE_MODULE: Readonly<Record<string, string>> = {
  ideas: "m01_idea",
};

const TABLE_PREFIX_MODULES: ReadonlyArray<readonly [string, string]> = [
  ["idea_", "m01_idea"],
  ["local_idea_review_", "m01_idea"],
  ["wiki_", "m02_wiki"],
  ["rel_", "m03_rel"],
  ["tl_", "m04_tl"],
  ["cal_", "m05_cal"],
  ["prop_", "m06_prop"],
  ["moc_", "m07_moc"],
  ["journey_", "m08_journey"],
  ["pub_", "m09_pub"],
  ["tr_", "m10_tr"],
];

const NO_RETRY_UNREADABLE_REASONS = new Set([
  "missing_codec",
  "unsupported_table",
  "missing_record",
]);

function moduleLabel(code: string): string | undefined {
  const key = `module.${code}`;
  return Object.hasOwn(messages, key) ? t(key) : undefined;
}

function tableModule(tableName: string): string | undefined {
  if (Object.hasOwn(EXACT_TABLE_MODULE, tableName))
    return EXACT_TABLE_MODULE[tableName];
  return TABLE_PREFIX_MODULES.find(([prefix]) =>
    tableName.startsWith(prefix),
  )?.[1];
}

function unreadableMessage(error: AppError): {
  message: string;
  closeOnly: boolean;
} | null {
  if (error.code !== "io.unreadable" || !error.fields?.length) return null;
  let closeOnly = false;
  const labels: string[] = [];
  for (const { field, reason_key } of error.fields) {
    if (!NO_RETRY_UNREADABLE_REASONS.has(reason_key)) continue;
    closeOnly = true;
    const code =
      reason_key === "missing_codec"
        ? field
        : reason_key === "unsupported_table"
          ? tableModule(field)
          : undefined;
    const label = code === undefined ? undefined : moduleLabel(code);
    if (label !== undefined && !labels.includes(label)) labels.push(label);
  }
  if (!closeOnly) return null;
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
// `scope`: ô của thẻ thu gọn nói thêm tên phạm vi (P-F42).
export function failedState(
  error: AppError | undefined,
  scope?: string,
): string {
  const reason =
    error?.code === "io.disk_full"
      ? ".disk_full"
      : error?.code === "io.permission"
        ? ".permission"
        : error?.code === "io.unreadable" &&
            backupReason(error) === "target_lost"
          ? ".target_lost"
          : "";
  return scope === undefined
    ? t(`settings.backup.state.failed${reason}`)
    : t(`settings.job.slot.failed${reason}`, { scope });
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
