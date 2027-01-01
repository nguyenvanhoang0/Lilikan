// Các mục của thanh trạng thái, theo thứ tự trên thanh (phiếu P-B76; A0 `sItem`, 4380–4408). Mã là mã đã đăng ký
// của `ui.status_items`, trùng bộ của Cài đặt (`status-items.test.js`, phiếu P-E26). Trạng thái lưu và lỗi sao lưu không nằm
// trong danh sách này: chúng luôn hiện, không tắt được và không vào ⋯.
export const STATUS_ITEMS = [
  "edit_right",
  "main_version",
  "words",
  "chars",
  "paragraph",
  "version",
  "language",
  "review_queue",
  "chapter_goal",
  "today_goal",
  "ideas",
  "session_time",
  "last_backup",
] as const;

// Chưa có nguồn số liệu ở app thật: không hiện ở thanh, menu trên thanh hay Cài đặt (phiếu P-E26).
export const UNSOURCED_ITEMS: readonly StatusItemId[] = [
  "language",
  "ideas",
  "session_time",
];
export const LIVE_STATUS_ITEMS: readonly StatusItemId[] = STATUS_ITEMS.filter(
  (id) => !UNSOURCED_ITEMS.includes(id),
);

export type StatusItemId = (typeof STATUS_ITEMS)[number];

export const DEFAULT_STATUS_ITEMS: readonly StatusItemId[] = [
  "edit_right",
  "main_version",
  "words",
  "paragraph",
  "version",
  "language",
  "review_queue",
];

export type SaveState = "saved" | "editing" | "saving" | "error";
export type StatusSize = "compact" | "medium";

export interface StatusValues {
  // Đang ở vùng viết của một tài liệu.
  readonly writing: boolean;
  readonly words: number;
  readonly characters: number;
  readonly paragraph: number;
  readonly paragraphs: number;
  readonly version: string;
  readonly isMainVersion: boolean;
  // Phiên bản chính khi đang viết bản khác; vắng khi chưa biết.
  readonly mainVersion?: string;
  // Ngôn ngữ của tài liệu và số ngôn ngữ của Truyện.
  readonly language: string;
  readonly languages: number;
  readonly reviewCount: number;
  // Bài tiếng Việt đếm tiếng, ngôn ngữ khác đếm từ; vắng thì là tiếng Việt (phiếu P-F79).
  readonly vietnamese?: boolean;
  // Số tiếng cần đạt; `null` khi chưa đặt.
  readonly goal: number | null;
  // Câu của mục tiêu ngày đã ghim; `null` khi không có hoặc không đọc được.
  readonly todayGoal: string | null;
  readonly ideas: number;
  readonly sessionMinutes: number;
  readonly frames: number;
  readonly tabs: number;
  // Tài liệu và tab của khung đang giữ quyền sửa.
  readonly editDoc: string;
  readonly editTab: string;
  // Tab có khung Chính.
  readonly mainTab: string;
  // Giờ sao lưu gần nhất; `null` khi chưa sao lưu lần nào.
  readonly backupAt: string | null;
  // `backupAt` là ngày, không phải giờ: lần gần nhất không phải hôm nay.
  readonly backupEarlier?: boolean;
}

type Shown = (values: StatusValues) => boolean;

const always: Shown = () => true;

// Mọi mục trừ Lần sao lưu thuộc vùng viết: không viết thì ẩn hết (A0; Quyết định TL 25/12). Bảng này chỉ ghi
// điều kiện riêng của từng mục.
const CONDITIONS: Record<StatusItemId, Shown> = {
  edit_right: ({ frames }) => frames > 1,
  main_version: ({ tabs }) => tabs > 1,
  words: always,
  chars: always,
  paragraph: always,
  version: ({ version }) => version !== "",
  language: ({ languages }) => languages > 1,
  review_queue: ({ reviewCount }) => reviewCount > 0,
  chapter_goal: ({ goal }) => goal !== null && goal > 0,
  today_goal: ({ todayGoal }) => todayGoal !== null,
  ideas: always,
  session_time: always,
  last_backup: ({ backupAt }) => backupAt !== null,
};

// Mục đang bật và có gì để nói, theo thứ tự trên thanh.
// Câu «Sao lưu lỗi» đứng riêng ở cuối thanh, không thay mục Lần sao lưu:
// Truyện khác lỗi thì giờ của Truyện đang viết vẫn đúng (phiếu P-E94, ca 2).
export function visibleItems(
  enabled: ReadonlySet<StatusItemId>,
  values: StatusValues,
): StatusItemId[] {
  return STATUS_ITEMS.filter(
    (id) =>
      enabled.has(id) &&
      (values.writing || id === "last_backup") &&
      CONDITIONS[id](values),
  );
}

const NUMBER = new Intl.NumberFormat("vi");

export interface StatusText {
  readonly key: string;
  readonly params?: Readonly<Record<string, string | number>>;
}

// Tab mang tên của chính tài liệu thì chỉ ghi một lần.
const isOneName = ({ editDoc, editTab }: StatusValues): boolean =>
  editTab === "" || editDoc === editTab;

export function itemText(id: StatusItemId, values: StatusValues): StatusText {
  const key = `resume.status.item.${id}`;
  switch (id) {
    case "edit_right":
      return isOneName(values)
        ? { key: `${key}_doc`, params: { doc: values.editDoc } }
        : { key, params: { doc: values.editDoc, tab: values.editTab } };
    case "main_version":
      return { key, params: { tab: values.mainTab } };
    case "words":
      return {
        key: values.vietnamese === false ? `${key}_words` : key,
        params: { count: NUMBER.format(values.words) },
      };
    case "chars":
      return { key, params: { count: NUMBER.format(values.characters) } };
    case "paragraph":
      return {
        key,
        params: { paragraph: values.paragraph, total: values.paragraphs },
      };
    case "version":
      return {
        key: values.isMainVersion
          ? `${key}_main`
          : values.mainVersion
            ? `${key}_other`
            : key,
        params: { version: values.version, main: values.mainVersion ?? "" },
      };
    case "language":
      return { key, params: { language: values.language } };
    case "review_queue":
      return { key, params: { count: values.reviewCount } };
    case "chapter_goal":
      return {
        key,
        params: {
          // Vượt dự kiến thì hiện đúng phần vượt (phiếu P-E56, ca 10).
          percent: Math.round((values.words / (values.goal ?? 1)) * 100),
        },
      };
    case "today_goal":
      return { key, params: { text: values.todayGoal ?? "" } };
    case "ideas":
      return { key, params: { count: values.ideas } };
    case "session_time":
      return { key, params: { minutes: values.sessionMinutes } };
    case "last_backup":
      return {
        key: values.backupEarlier ? `${key}_earlier` : key,
        params: { time: values.backupAt ?? "" },
      };
  }
}

// Chú giải của một mục. Mục mang tên bị cắt bằng «…» khi thiếu chỗ, nên chú giải ghi đủ tên (phiếu P-F20).
export function itemTip(id: StatusItemId, values: StatusValues): StatusText {
  const key = `resume.status.tip.${id}`;
  if (id === "edit_right")
    return isOneName(values)
      ? { key: `${key}_doc`, params: { doc: values.editDoc } }
      : {
          key: `${key}_doc_tab`,
          params: { doc: values.editDoc, tab: values.editTab },
        };
  if (id === "main_version")
    return { key: `${key}_tab`, params: { tab: values.mainTab } };
  if (id === "chapter_goal" && values.goal !== null)
    return {
      key: values.vietnamese === false ? `${key}_words` : key,
      params: {
        count: NUMBER.format(values.words),
        goal: NUMBER.format(values.goal),
      },
    };
  if (id === "words" && values.vietnamese === false)
    return { key: `${key}_words` };
  return { key };
}

// Hai mục mang tên bài, tên tab: thiếu chỗ thì co tới bề rộng này trước khi mục nào phải vào ⋯.
const NAME_ITEMS: readonly StatusItemId[] = ["edit_right", "main_version"];
export const NAME_MIN = 160;

export const canShrink = (id: StatusItemId, width: number): boolean =>
  NAME_ITEMS.includes(id) && width > NAME_MIN;

export interface MeasuredItem {
  readonly id: StatusItemId;
  // Bề rộng khi đủ chữ.
  readonly width: number;
}

// Vào ⋯ sau các mục khác, mục đứng trước ở lại lâu hơn: Phiên bản là chỗ duy nhất cho biết đang viết bản nào (phiếu
// P-F69, HD-224), kế đó là Số tiếng (phiếu P-F20, hàng 3).
const LAST_TO_FOLD: readonly StatusItemId[] = ["version", "words"];

// Các mục phải vào ⋯: từ cuối lên, trừ `LAST_TO_FOLD`. `available` là chỗ còn lại sau những thứ luôn hiện. Mỗi
// mục tốn thêm một khe.
export function foldedItems(
  items: readonly MeasuredItem[],
  gap: number,
  available: number,
  moreWidth: number,
): StatusItemId[] {
  const least = ({ id, width }: MeasuredItem) =>
    (canShrink(id, width) ? NAME_MIN : width) + gap;
  const total = items.reduce((sum, item) => sum + least(item), 0);
  if (total <= available) return [];
  let left = available - moreWidth - gap;
  const byWorth = [
    ...LAST_TO_FOLD.flatMap((id) => items.filter((item) => item.id === id)),
    ...items.filter(({ id }) => !LAST_TO_FOLD.includes(id)),
  ];
  const kept = byWorth.findIndex((item) => (left -= least(item)) < 0);
  const folded = new Set(byWorth.slice(kept).map(({ id }) => id));
  return items.map(({ id }) => id).filter((id) => folded.has(id));
}
