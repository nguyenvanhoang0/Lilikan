// Kiểu và luật của màn nhập gói, xuất Markdown (phiếu P-B85). Không biết dữ liệu mẫu hay lệnh thật.
import type { ErrorAdvice } from "../../bridge/app-commands";
import type { AppError } from "../../types/gen/AppError";
import type { ImportKindCount } from "../../types/gen/ImportKindCount";
import type { VaultImportDecision } from "../../types/gen/VaultImportDecision";
import type { VaultImportMatch } from "../../types/gen/VaultImportMatch";
import type { VaultJobStatusRes } from "../../types/gen/VaultJobStatusRes";

// «Bỏ mục này» không có trong lệnh: mục đó không được gửi quyết định (B4 mục 9).
export type ImportChoice = VaultImportDecision | "skip";

// Mục cùng ID mà khác nội dung.
export interface ImportItem extends Pick<VaultImportMatch, "id" | "kind"> {
  readonly title: string;
  // Tên các Truyện đang dùng mục Dùng chung; trống với mục thuộc riêng một Truyện.
  readonly stories: readonly string[];
  // Cùng ID phiên bản nhưng khác nội dung: không dùng lại, không thay được.
  readonly collides: boolean;
  readonly edited: { readonly local: number; readonly incoming: number } | null;
  // Câu nói vì sao không chép riêng mục này được; trống khi chép được.
  readonly copy_blocked: string | null;
  // Câu nói vì sao không nhận bản trong gói được; trống khi nhận được.
  readonly take_blocked: string | null;
  // Các câu nói phần nào khác nhau mà nhận bản trong gói vẫn giữ như máy này.
  readonly kept: readonly string[];
}

// Một trường mà máy và gói đặt hai kiểu; còn một trường thì lõi từ chối cả lượt nhập.
export interface FieldConflict {
  readonly key: string;
  readonly label: string;
  readonly local: string;
  readonly incoming: string;
}

export interface ImportPreview {
  readonly file_name: string;
  // Câu nêu phạm vi của gói.
  readonly scope: string;
  readonly commit_seq: number;
  readonly created_ms: number;
  // Số liên kết tới hồ sơ Wiki không có trong gói và trong kho.
  readonly missing_links: number;
  readonly new_count: number;
  readonly same_count: number;
  readonly kinds: readonly ImportKindCount[];
  readonly items: readonly ImportItem[];
  readonly conflicts: readonly FieldConflict[];
  // Trống khi gói không phải một Truyện. `blocked` là lý do không chép được cả Truyện.
  readonly story: {
    readonly id: string;
    readonly title: string;
    readonly blocked: string | null;
  } | null;
  // Gói cả Thư viện của kho khác: lõi luôn từ chối nhập.
  readonly other_library: boolean;
  // Thư mục vừa chọn còn bản mới hơn của gói này nhưng không đọc được (phiếu P-C50).
  readonly newer_unreadable: boolean;
  // Tên các phần của gói mà bản Lilikan này chưa hiểu.
  readonly unsupported: readonly string[];
}

// Một gói nhận ra trong thư mục vừa chọn (P-A90, ca 14).
export interface FoundPackage {
  readonly path: string;
  readonly title: string;
  // Giờ công bố, dạng đọc được.
  readonly published: string;
  // Còn bản mới hơn nhưng không đọc được (phiếu P-C50).
  readonly newer_unreadable: boolean;
}

export interface FoundPackages {
  // Gói công bố sau đứng trước.
  readonly packages: readonly FoundPackage[];
  // Có bản sao lưu cả Thư viện của kho khác, chỉ phục hồi được ở kho mới.
  readonly other_library: boolean;
}

export interface ImportRequest {
  readonly decisions: Readonly<Record<string, VaultImportDecision>>;
  readonly allow_partial: boolean;
}

// Điều đang chọn trên màn, để mở lại màn khi việc còn chạy thì thấy đúng.
export interface ImportForm {
  readonly choices: Choices;
  // Chép cả Truyện thay vì nhập từng mục.
  readonly copyStory: boolean;
}

export interface KindTotal {
  readonly kind: string;
  readonly count: number;
}

export interface ImportResult {
  // Tên Truyện vừa chép; trống khi nhập từng mục.
  readonly copied: string | null;
  readonly kinds: readonly KindTotal[];
  // Tên các mục đổi sau khi xem trước nên chưa xử lý.
  readonly unresolved: readonly string[];
  // Tên các mục tác giả để nguyên như trong kho (phiếu P-F98).
  readonly kept: readonly string[];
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

// Lựa chọn trên màn của lượt đang hiện, để mở lại màn thấy đúng biểu mẫu.
export type ExportForm = Omit<ExportRequest, "replace_existing" | "directory">;

export interface ExportResult {
  readonly directory: string;
  readonly count: number;
  // Trống khi lệnh không trả tên tệp: xuất Quyển hoặc cả Truyện.
  readonly files: readonly string[];
  readonly truncated: boolean;
  // Tệp của lượt trước nay thừa, và số tệp lấy từ Lưu trữ (phiếu P-G29).
  readonly leftovers?: readonly string[];
  readonly archived?: number;
  // Chỉ có ở gói Truyện (phiếu P-A90).
  readonly size_bytes?: number;
  // Việc đã xuất, để «Mở thư mục» sau khi đóng thẻ.
  readonly job_id?: string;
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
  JobTrouble & {
    readonly title: string;
    // Lượt xuất gói Truyện, không phải Markdown (phiếu P-A90).
    readonly package?: boolean;
  };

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

// Lựa chọn dùng được: bỏ «Tạo bản sao», «Nhận từ gói» khi lõi không cho.
export function choicesFor(item: ImportItem): readonly ImportChoice[] {
  return shownChoices(item).filter(
    (choice) =>
      (choice !== "copy" || item.copy_blocked === null) &&
      (choice !== "take_incoming" || item.take_blocked === null),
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

// Chép cả Truyện: mục thuộc Truyện đi theo bản sao, mục Dùng chung vẫn theo lựa chọn riêng.
export function copyStoryRequest(
  preview: ImportPreview,
  choices: Choices,
): ImportRequest {
  const request = importRequest(preview, choices);
  return preview.story === null
    ? request
    : {
        ...request,
        decisions: { ...request.decisions, [preview.story.id]: "copy" },
      };
}

// Mục phải hỏi khi chép cả Truyện.
export function sharedItems(preview: ImportPreview): readonly ImportItem[] {
  return preview.items.filter(({ stories }) => stories.length > 0);
}

// Loại mà lõi chỉ thêm mốc mới khi nhận từ gói, nên chữ cũ còn xem lại được. Mọi loại khác, kể cả loại màn chưa biết,
// bị ghi đè tại chỗ (phiếu P-F98).
const KEEPS_HISTORY: ReadonlySet<string> = new Set(["chapter", "doc"]);

// Loại của các mục nhận được từ gói, chia theo việc bản trong kho còn hay mất.
export function takenKinds(items: readonly ImportItem[]): {
  readonly kept: readonly string[];
  readonly replaced: readonly string[];
} {
  const kinds = new Set(
    items
      .filter((item) => choicesFor(item).includes("take_incoming"))
      .map(({ kind }) => kind),
  );
  return {
    kept: [...kinds].filter((kind) => KEEPS_HISTORY.has(kind)),
    replaced: [...kinds].filter((kind) => !KEEPS_HISTORY.has(kind)),
  };
}

export function nothingNew(preview: ImportPreview): boolean {
  return (
    preview.new_count === 0 &&
    preview.items.length === 0 &&
    preview.conflicts.length === 0
  );
}

// Số mục ghi vào kho theo loại: mục mới, và mục nhận từ gói hay tạo bản sao. `unresolved` là ID mục lõi chưa ghi.
export function importedKinds(
  preview: ImportPreview,
  request: ImportRequest,
  unresolved: ReadonlySet<string> = new Set(),
): readonly KindTotal[] {
  const totals = new Map(
    preview.kinds.map((entry) => [entry.kind, entry.new] as const),
  );
  for (const { id, kind } of preview.items) {
    const decision = request.decisions[id];
    if (
      decision !== undefined &&
      decision !== "keep_local" &&
      !unresolved.has(id)
    )
      totals.set(kind, (totals.get(kind) ?? 0) + 1);
  }
  return [...totals]
    .filter(([, count]) => count > 0)
    .map(([kind, count]) => ({ kind, count }));
}

// Tên các mục để nguyên «Giữ trong kho». Chép cả Truyện thì chỉ kể mục Dùng chung, vì các mục khác không được hỏi.
export function keptTitles(
  preview: ImportPreview,
  request: ImportRequest,
  unresolved: ReadonlySet<string> = new Set(),
): readonly string[] {
  const { story } = preview;
  const copied = story !== null && request.decisions[story.id] === "copy";
  return (copied ? sharedItems(preview) : preview.items)
    .filter(
      ({ id }) => request.decisions[id] === "keep_local" && !unresolved.has(id),
    )
    .map(({ title }) => title);
}

export function kindSum(kinds: readonly KindTotal[]): number {
  return kinds.reduce((sum, { count }) => sum + count, 0);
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
