// Dữ liệu mẫu của màn nhập gói và xuất Markdown (phiếu P-B85), dựng từ `SAMPLE_WORKSPACE`; phần kho mẫu chưa có
// thì ghi ngay ở đây. Thay đổi giữ trong bộ nhớ; tải lại trang thì về như đầu.
import { t } from "../../i18n/translate";
import messages from "../../i18n/vi.json";
import { SAMPLE_WORKSPACE } from "../../samples/workspace";
import type { ViewState } from "../../shell/view-state";
import type { AppError } from "../../types/gen/AppError";
import type {
  ExportEntry,
  ExportRequest,
  ExportResult,
  ExportStory,
  ImportItem,
  ImportPreview,
  TransferError,
  TransferJob,
} from "./transfer";

const STORY_TITLE = SAMPLE_WORKSPACE.stories[0]?.title ?? "";
const CREATED_MS = new Date(2026, 11, 5, 18, 2).getTime();
const MANY_ITEMS = 500;

function item(
  id: string,
  title: string,
  extra: Partial<ImportItem> = {},
): ImportItem {
  return {
    id,
    title,
    kind: "chapter",
    stories: [],
    collides: false,
    edited: null,
    copy_blocked: null,
    take_blocked: null,
    kept: [],
    ...extra,
  };
}

const DIFFERING: readonly ImportItem[] = [
  item("chapter-12", "Chương 12 · Cầu Bến Gió", {
    edited: { local: new Date().setHours(11, 42, 0, 0), incoming: CREATED_MS },
  }),
  item("chapter-14", "Chương 14 · Lá thư gấp tư"),
  item("wiki-sau", "Ông Sáu", {
    kind: "wiki_profile",
    stories: [STORY_TITLE, "Đồ ma lệnh"],
  }),
  item("chapter-34", "Chương 34 · Ra cửa sông", {
    copy_blocked: t("transfer.import.copy_blocked.volume", {
      volume: "Quyển 3",
    }),
  }),
];
const COLLIDING = item("chapter-9", "Chương 9 · Nước lên", { collides: true });

export type ImportCase = "same" | "new_only" | "partial";

// `?case=`: gói trùng hết, gói chỉ có mục mới, gói có phần Lilikan chưa hiểu.
export function importPreview(
  situation: ViewState,
  sampleCase: string | null,
): ImportPreview {
  const base: ImportPreview = {
    file_name: "Mua-gio-chuong.lilikan",
    scope: t("transfer.import.scope_story", { title: STORY_TITLE }),
    commit_seq: 355,
    created_ms: CREATED_MS,
    missing_links: 2,
    new_count: 14,
    same_count: 120,
    kinds: [
      { kind: "chapter", new: 12, same: 118, different: 3, collides: 1 },
      { kind: "wiki_profile", new: 2, same: 2, different: 1, collides: 0 },
    ],
    items: [...DIFFERING, COLLIDING],
    conflicts: [],
    story: { id: "story-1", title: STORY_TITLE, blocked: null },
    other_library: false,
    newer_unreadable: false,
    unsupported: [],
  };
  if (situation === "many") {
    const more = Array.from(
      { length: MANY_ITEMS - DIFFERING.length },
      (_, index) => item(`extra-${index}`, `Chương ${index + 15}`),
    );
    return { ...base, items: [...DIFFERING, ...more, COLLIDING] };
  }
  switch (sampleCase as ImportCase | null) {
    case "same":
      return { ...base, missing_links: 0, new_count: 0, kinds: [], items: [] };
    case "new_only":
      return { ...base, items: [] };
    case "partial":
      return { ...base, unsupported: ["Lịch hư cấu"] };
    default:
      return base;
  }
}

export function packageSize(preview: ImportPreview): number {
  return preview.new_count + preview.same_count + preview.items.length;
}

const VOLUMES = [
  { id: "volume-1", name: "Quyển 1", title: "Đầu mùa", chapters: 6 },
  { id: "volume-2", name: "Quyển 2", title: "Gió chướng", chapters: 25 },
  { id: "volume-3", name: "Quyển 3", title: "Ra cửa sông", chapters: 9 },
];
export const SAMPLE_VOLUME_ID = "volume-2";

const CHAPTER_TITLES: Readonly<Record<number, string>> = {
  7: "Cầu Bến Gió",
  8: "Lá thư gấp tư",
  9: "Nước lên",
};
const STORY_CHAPTERS = VOLUMES.reduce((sum, { chapters }) => sum + chapters, 0);
// Chương đang ở Lưu trữ của mỗi phạm vi mẫu có từ hai Chương trở lên.
const ARCHIVED_CHAPTERS = 2;

function chapterTitle(position: number): string {
  return CHAPTER_TITLES[position] ?? `Chương ${position}`;
}

const chapters: readonly ExportEntry[] = Array.from(
  { length: STORY_CHAPTERS },
  (_, index) => ({
    id: `chapter-${index + 1}`,
    label: `${index + 1} · ${chapterTitle(index + 1)}`,
  }),
);

// Các Truyện khác của kho mẫu chỉ có một Chương, chưa chia Quyển.
export const EXPORT_STORIES: readonly ExportStory[] =
  SAMPLE_WORKSPACE.stories.map(({ story_id, title }, index) => ({
    id: story_id,
    label: title,
    volumes:
      index === 0
        ? VOLUMES.map(({ id, name, title: volume, chapters: count }) => ({
            id,
            label: `${name} · ${volume} · ${count} Chương`,
          }))
        : [],
    chapters: index === 0 ? chapters : chapters.slice(0, 1),
  }));

export const SAMPLE_DIRECTORY = "D:\\Xuất\\Mùa gió chướng";
// Thư mục mà nút «Chọn…» của bản mẫu trả về.
export const PICKED_DIRECTORY =
  "D:\\Tài liệu\\Truyện dài đang viết\\Bản gửi biên tập tháng Mười hai\\Mùa gió chướng\\Markdown";

function positions(request: ExportRequest): number[] {
  const whole = request.story_id === EXPORT_STORIES[0]?.id ? STORY_CHAPTERS : 1;
  let first = 1;
  let count = whole;
  if (request.scope === "chapter") {
    first = Number(request.entry_id?.replace("chapter-", ""));
    count = 1;
  } else if (request.scope === "volume") {
    const index = VOLUMES.findIndex(({ id }) => id === request.entry_id);
    count = VOLUMES[index]?.chapters ?? 0;
    first += VOLUMES.slice(0, index).reduce(
      (sum, volume) => sum + volume.chapters,
      0,
    );
  }
  if (request.include_archived && count > 1) count += ARCHIVED_CHAPTERS;
  return Array.from({ length: count }, (_, index) => first + index);
}

// Kết quả mẫu luôn có một tên bị rút gọn.
export function exportResult(request: ExportRequest): ExportResult {
  return {
    directory: request.directory,
    count: positions(request).length,
    files: positions(request).map(
      (position) =>
        `${String(position).padStart(3, "0")}-${chapterTitle(position)}.md`,
    ),
    truncated: true,
  };
}

export function exportName(request: ExportRequest): string {
  const story = EXPORT_STORIES.find(({ id }) => id === request.story_id);
  if (request.scope === "volume")
    return VOLUMES.find(({ id }) => id === request.entry_id)?.name ?? "";
  if (request.scope === "chapter")
    return (
      story?.chapters?.find(({ id }) => id === request.entry_id)?.label ?? ""
    );
  return story?.label ?? "";
}

// Phạm vi đã xuất, theo thư mục: xuất lại cùng chỗ thì tệp đã có.
const exported = new Set<string>();

function exportKey(request: ExportRequest): string {
  const { directory, story_id, scope, entry_id } = request;
  return [directory, story_id, scope, entry_id].join("|");
}

export function filesExist(request: ExportRequest): boolean {
  return !request.replace_existing && exported.has(exportKey(request));
}

export function rememberExport(request: ExportRequest): void {
  exported.add(exportKey(request));
}

const STEP_MS = 500;

// Một việc nền mẫu: chờ tới lượt, chạy theo lô `step` mục, rồi xong. Trả hàm dừng.
export function runJob(
  title: string,
  total: number,
  step: number,
  doneCount: number,
  onchange: (job: TransferJob) => void,
): () => void {
  let count = 0;
  onchange({ title, phase: "queued", item_count: 0, error: null });
  const timer = setInterval(() => {
    if (count === total) {
      clearInterval(timer);
      onchange({ title, phase: "done", item_count: doneCount, error: null });
      return;
    }
    count = Math.min(count + step, total);
    onchange({ title, phase: "running", item_count: count, error: null });
  }, STEP_MS);
  return () => clearInterval(timer);
}

export function stoppedJob(job: TransferJob): TransferJob {
  return { ...job, phase: "cancelled", error: appError("op.cancelled") };
}

function appError(code: string, reason?: string): AppError {
  return {
    code,
    retry: code === "op.timeout" || code === "op.cancelled",
    detail: null,
    fields: reason ? [{ field: "path", reason_key: reason }] : null,
  };
}

// `?error=<mã>` hoặc `?error=<mã>.<lý do>`; mã luôn có hai đoạn.
export function sampleErrorJob(
  value: string | null,
  title: string,
): TransferJob | null {
  if (!value) return null;
  const [group, name, reason] = value.split(".");
  const error = appError(`${group}.${name}`, reason);
  return {
    title,
    phase: error.code === "op.cancelled" ? "cancelled" : "failed",
    item_count: 0,
    error,
  };
}

const MISSING_ASSETS = 3;

const CHOOSE_FILE = ["choose", "settings.restore.choose_other"] as const;
const CHOOSE_FOLDER = ["choose", "settings.backup.choose_other"] as const;
// Nút của từng dòng Bảng lỗi B4, theo mã hoặc theo mã kèm lý do. Mã không có ở đây thì chỉ đóng.
const ERROR_ACTIONS: Readonly<
  Record<string, readonly [TransferError["action"], string]>
> = {
  "io.disk_full": ["choose", "settings.backup.change_destination"],
  "op.timeout": ["retry", "settings.backup.retry"],
  "io.unreadable.target_lost": ["choose", "settings.backup.choose_again"],
  "io.unreadable.synced_destination": [
    "choose",
    "settings.backup.choose_local",
  ],
  "io.unreadable": CHOOSE_FILE,
  "io.legacy_encoding": CHOOSE_FILE,
  "input.invalid.path_rejected": CHOOSE_FOLDER,
  "io.permission": CHOOSE_FOLDER,
  "vault.id_mismatch": CHOOSE_FOLDER,
  "conflict.state": ["review", "settings.restore.review_again"],
  "op.cancelled": ["retry", "settings.job.restart"],
};

// Hàm giả theo đúng Bảng lỗi B4; phiếu nối dây thay bằng `backupError()`.
export function sampleError(error: AppError): TransferError {
  const reason = error.fields?.find(({ reason_key }) =>
    Object.hasOwn(messages, `loi.${error.code}.${reason_key}`),
  )?.reason_key;
  const key = reason ? `${error.code}.${reason}` : error.code;
  const [action, label] = ERROR_ACTIONS[key] ??
    ERROR_ACTIONS[error.code] ?? ["close", "settings.common.close"];
  return {
    message: t(
      Object.hasOwn(messages, `loi.${key}`) ? `loi.${key}` : "loi.internal.bug",
      reason === "missing_asset" ? { count: MISSING_ASSETS } : undefined,
    ),
    action,
    label: t(label),
  };
}
