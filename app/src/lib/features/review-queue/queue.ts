// Kiểu và phép lọc của Cần xử lý (phiếu P-B81); không đọc bộ mẫu.

// Giá trị mặc định của `lib.page_size` trong danh_muc_ma.toml.
export const DEFAULT_PAGE_SIZE = 24;

// Tập `review_queue.state` của DDL.
export const REVIEW_STATES = ["open", "done", "dismissed", "stale"] as const;
export type ReviewState = (typeof REVIEW_STATES)[number];

// Khóa nguồn hiển thị theo bản thử A26, xếp như dropdown của bản sao. Phiếu nối lệnh ánh xạ sang mã phần.
export const REVIEW_SOURCES = [
  "kt",
  "wt",
  "gl",
  "tl",
  "xh",
  "lq",
  "xc",
  "gh",
] as const;
export type ReviewSource =
  (typeof REVIEW_SOURCES)[number] | import("./kinds").Source | "other";

// Việc đang mở còn thiếu gì; chọn nhãn tình trạng và nút xác nhận.
export type ReviewNeed = "review" | "relink" | "time";

export interface RelinkParagraph {
  paragraph_id: string;
  text: string;
}

export interface RelinkTarget {
  name: string;
  chapter: string;
  // Mốc của đoạn gốc, ví dụ «bản 2.3».
  origin_label: string;
  origin_text: string;
  paragraphs: readonly RelinkParagraph[];
}

// Phần một nguồn gửi về Cần xử lý. `(source_part, dedupe_key)` là duy nhất.
export interface ReviewFinding {
  source_part: ReviewSource;
  dedupe_key: string;
  title: string;
  subject: string;
  source_label: string;
  need: ReviewNeed;
  action: string;
  place: string;
  guide: string;
  // Chỉ việc mất chỗ gắn mới có.
  relink?: RelinkTarget;
}

export interface ReviewItem extends ReviewFinding {
  item_id: string;
  // Để trống tới khi phiếu nối lệnh ánh xạ nguồn sang danh mục `review_item`.
  item_kind: null;
  state: ReviewState;
}

export type RelinkResult = "saved" | "para_changed";

export interface ReviewFilter {
  // Trống là mọi nguồn.
  source: ReviewSource | "";
  // Trống là mọi tình trạng.
  state: ReviewState | "";
}

export const DEFAULT_FILTER: ReviewFilter = { source: "", state: "open" };

export function isDefaultFilter(filter: ReviewFilter): boolean {
  return (
    filter.source === DEFAULT_FILTER.source &&
    filter.state === DEFAULT_FILTER.state
  );
}

export function filterItems(
  items: readonly ReviewItem[],
  filter: ReviewFilter,
): ReviewItem[] {
  return items.filter(
    (item) =>
      (filter.source === "" || item.source_part === filter.source) &&
      (filter.state === "" || item.state === filter.state),
  );
}

export function findExisting<T extends ReviewFinding>(
  items: readonly T[],
  finding: ReviewFinding,
): T | undefined {
  return items.find(
    (item) =>
      item.source_part === finding.source_part &&
      item.dedupe_key === finding.dedupe_key,
  );
}

export type ReviewCommand = "dismiss" | "close" | "reopen";

// Lệnh ở ⋯ theo tình trạng. Nguồn đã đổi thì chỉ nguồn mới mở lại được việc.
export function commandsFor(state: ReviewState): readonly ReviewCommand[] {
  if (state === "open") return ["dismiss", "close"];
  if (state === "stale") return ["close"];
  return ["reopen"];
}

// Hồ sơ trùng và mâu thuẫn dữ liệu có thể là chủ ý của tác giả (A1.2 #118).
const INTENDED_SOURCES: readonly ReviewSource[] = ["kt", "wt"];

export const mayBeIntended = (source: ReviewSource): boolean =>
  INTENDED_SOURCES.includes(source);
