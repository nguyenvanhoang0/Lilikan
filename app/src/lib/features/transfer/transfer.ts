// Kiểu và luật của màn nhập gói, xuất Markdown (phiếu P-B85). Không biết dữ liệu mẫu hay lệnh thật.
import type { ErrorAdvice } from "../../bridge/app-commands";
import type { AppError } from "../../types/gen/AppError";
import type { VaultImportDecision } from "../../types/gen/VaultImportDecision";
import type { VaultImportMatch } from "../../types/gen/VaultImportMatch";
import type { VaultJobStatusRes } from "../../types/gen/VaultJobStatusRes";

// «Bỏ mục này» không có trong lệnh: mục đó không được gửi quyết định (B4 mục 9).
export type ImportChoice = VaultImportDecision | "skip";

// Mục cùng ID mà khác nội dung. `VaultImportMatch` chưa có tên và hai mốc sửa.
export interface ImportItem extends Pick<VaultImportMatch, "id" | "kind"> {
  readonly title: string;
  // Tên các Truyện đang dùng mục.
  readonly stories: readonly string[];
  // Cùng ID phiên bản nhưng khác nội dung: không dùng lại, không thay được.
  readonly collides: boolean;
  readonly edited: { readonly local: number; readonly incoming: number } | null;
  // Câu nói vì sao không chép riêng mục này được; trống khi chép được.
  readonly copy_blocked: string | null;
}

export interface ImportPreview {
  readonly file_name: string;
  readonly story_title: string;
  readonly commit_seq: number;
  readonly created_ms: number;
  // Số liên kết tới hồ sơ Wiki không có trong gói và trong kho.
  readonly missing_links: number;
  readonly new_count: number;
  readonly same_count: number;
  readonly items: readonly ImportItem[];
  // Tên các phần của gói mà bản Lilikan này chưa hiểu.
  readonly unsupported: readonly string[];
}

export interface ImportRequest {
  readonly decisions: Readonly<Record<string, VaultImportDecision>>;
  readonly allow_partial: boolean;
}

export type ExportScope = "chapter" | "volume" | "story";

export interface ExportEntry {
  readonly id: string;
  readonly label: string;
  // Tên ngắn trên thẻ việc nền; trống thì dùng `label`.
  readonly name?: string;
  // Số Chương đang dùng và số Chương ở Lưu trữ của Quyển hay Truyện; trống là chưa biết.
  readonly active?: number;
  readonly archived?: number;
}

// Quyển và Chương là `null` khi chưa đọc xong.
export interface ExportStory extends ExportEntry {
  readonly volumes: readonly ExportEntry[] | null;
  readonly chapters: readonly ExportEntry[] | null;
}

export interface ExportRequest {
  readonly story_id: string;
  readonly scope: ExportScope;
  // Chương hoặc Quyển được chọn; trống khi xuất cả Truyện.
  readonly entry_id: string | null;
  readonly include_archived: boolean;
  readonly replace_existing: boolean;
  readonly directory: string;
}

export interface ExportResult {
  readonly directory: string;
  readonly count: number;
  // Trống khi lệnh không trả tên tệp: xuất Quyển hoặc cả Truyện.
  readonly files: readonly string[];
  readonly truncated: boolean;
  // Tệp của lượt trước nay thừa, và số tệp lấy từ Lưu trữ (phiếu P-G29).
  readonly leftovers?: readonly string[];
  readonly archived?: number;
}

// Lỗi quanh một việc còn chạy (phiếu P-E56), khác `error` là lỗi của chính việc: chỉ `phase` mới nói việc đã hỏng.
export interface JobTrouble {
  // Đã thôi hỏi tiến độ, chờ tác giả bấm «Kiểm tra lại».
  readonly checkError?: AppError | null;
  // Lệnh hủy gần nhất không thành.
  readonly cancelError?: AppError | null;
}

export type TransferJob = Pick<
  VaultJobStatusRes,
  "phase" | "item_count" | "error"
> &
  JobTrouble & { readonly title: string };

export type TransferError = ErrorAdvice;

// Tay cầm của khung và thẻ việc nền để màn dời focus.
export interface FocusHandle {
  focus: () => void;
}

export type MapTransferError = (error: AppError) => TransferError;

export type Choices = Readonly<Record<string, ImportChoice>>;

const DIFFERING: readonly ImportChoice[] = [
  "keep_local",
  "take_incoming",
  "copy",
];
const COLLIDING: readonly ImportChoice[] = ["skip", "copy"];

// Mọi lựa chọn hiện ở mục, gồm cả «Tạo bản sao» đang bị chặn.
export function shownChoices(item: ImportItem): readonly ImportChoice[] {
  return item.collides ? COLLIDING : DIFFERING;
}

// Lựa chọn dùng được: mục không chép riêng được thì không có «Tạo bản sao».
export function choicesFor(item: ImportItem): readonly ImportChoice[] {
  return shownChoices(item).filter(
    (choice) => choice !== "copy" || item.copy_blocked === null,
  );
}

// Mục chưa chọn, hoặc lựa chọn cũ không còn hợp với mục, thì về cách không đổi gì đang có.
export function choiceOf(item: ImportItem, choices: Choices): ImportChoice {
  const allowed = choicesFor(item);
  const chosen = choices[item.id];
  if (chosen !== undefined && allowed.includes(chosen)) return chosen;
  return item.collides ? "skip" : "keep_local";
}

// «Áp cho tất cả» chỉ đổi những mục có lựa chọn đó.
export function applyToAll(
  items: readonly ImportItem[],
  choices: Choices,
  choice: ImportChoice,
): Choices {
  const changed = items
    .filter((item) => choicesFor(item).includes(choice))
    .map((item) => [item.id, choice] as const);
  return { ...choices, ...Object.fromEntries(changed) };
}

export function importRequest(
  preview: ImportPreview,
  choices: Choices,
): ImportRequest {
  const decisions: Record<string, VaultImportDecision> = {};
  for (const item of preview.items) {
    const choice = choiceOf(item, choices);
    if (choice !== "skip") decisions[item.id] = choice;
  }
  return { decisions, allow_partial: preview.unsupported.length > 0 };
}

export function nothingNew(preview: ImportPreview): boolean {
  return preview.new_count === 0 && preview.items.length === 0;
}

// Vì sao phạm vi đang chọn không có gì để xuất; `null` là có, hoặc chưa biết.
export function emptyReason(
  target: Pick<ExportEntry, "active" | "archived"> | null | undefined,
  includeArchived: boolean,
): "none" | "archived" | null {
  if (target?.active !== 0) return null;
  if ((target.archived ?? 0) === 0) return "none";
  return includeArchived ? null : "archived";
}

// Việc còn chạy thì chỉ có thể hủy, chưa đóng thẻ được.
export function jobActive(job: TransferJob | null): boolean {
  return job?.phase === "queued" || job?.phase === "running";
}

// Câu của lệnh hủy vừa bấm đứng trước câu của lượt hỏi tiến độ.
export function jobTrouble(job: JobTrouble): AppError | null {
  return job.cancelError ?? job.checkError ?? null;
}

// Số lượt hỏi tiến độ bận liền nhau thì thôi tự hỏi (phiếu P-E56, ca 1).
const BUSY_READS_LIMIT = 10;

// Lượt hỏi tiến độ vừa lỗi có tự hỏi lại không; `busyReads` tính cả lượt này.
export function readsAgain(error: AppError, busyReads: number): boolean {
  return (
    (error.code === "db.busy" || error.code === "op.timeout") &&
    busyReads < BUSY_READS_LIMIT
  );
}

// Tệp trùng tên ở thư mục đích: hỏi trước khi thay, không phải một dòng của bảng lỗi.
export function asksToReplace(error: AppError | null | undefined): boolean {
  return existingFiles(error).length > 0;
}

export function existingFiles(
  error: AppError | null | undefined,
): readonly string[] {
  if (error?.code !== "conflict.state") return [];
  return (error.fields ?? [])
    .filter(({ reason_key }) => reason_key === "exists")
    .map(({ field }) => field);
}
