// Các mục của thanh trạng thái (phiếu P-B76; A0 `sItem`, 4380–4408). Trạng thái lưu và lỗi sao lưu không nằm
// trong danh sách này: chúng luôn hiện, không tắt được và không vào ⋯.
export const STATUS_ITEMS = [
  "edit_rights",
  "main_version",
  "words",
  "characters",
  "paragraph",
  "version",
  "language",
  "review",
  "goal",
  "ideas",
  "session",
  "backup",
] as const;

export type StatusItemId = (typeof STATUS_ITEMS)[number];

export const DEFAULT_STATUS_ITEMS: readonly StatusItemId[] = [
  "edit_rights",
  "main_version",
  "words",
  "paragraph",
  "version",
  "language",
  "review",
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
  // Ngôn ngữ của tài liệu và số ngôn ngữ của Truyện.
  readonly language: string;
  readonly languages: number;
  readonly reviewCount: number;
  // Số tiếng cần đạt; `null` khi chưa đặt.
  readonly goal: number | null;
  readonly ideas: number;
  readonly sessionMinutes: number;
  readonly frames: number;
  readonly tabs: number;
  // Tài liệu và tab của khung đang giữ quyền sửa.
  readonly editDoc: string;
  readonly editTab: string;
  // Tab đang chứa bản chính.
  readonly mainTab: string;
  // Giờ sao lưu gần nhất; `null` khi chưa sao lưu lần nào.
  readonly backupAt: string | null;
}

type Shown = (values: StatusValues) => boolean;

const always: Shown = () => true;

// Mọi mục trừ Lần sao lưu thuộc vùng viết: không viết thì ẩn hết (A0; Quyết định TL 25/12). Bảng này chỉ ghi
// điều kiện riêng của từng mục.
const CONDITIONS: Record<StatusItemId, Shown> = {
  edit_rights: ({ frames }) => frames > 1,
  main_version: ({ tabs }) => tabs > 1,
  words: always,
  characters: always,
  paragraph: always,
  version: always,
  language: ({ languages }) => languages > 1,
  review: ({ reviewCount }) => reviewCount > 0,
  goal: ({ goal }) => goal !== null && goal > 0,
  ideas: always,
  session: always,
  backup: ({ backupAt }) => backupAt !== null,
};

// Mục đang bật và có gì để nói, theo thứ tự trên thanh. Sao lưu lỗi thì câu lỗi thay mục Lần sao lưu.
export function visibleItems(
  enabled: ReadonlySet<StatusItemId>,
  values: StatusValues,
  backupError: boolean,
): StatusItemId[] {
  return STATUS_ITEMS.filter(
    (id) =>
      enabled.has(id) &&
      (values.writing || id === "backup") &&
      CONDITIONS[id](values) &&
      !(id === "backup" && backupError),
  );
}

const NUMBER = new Intl.NumberFormat("vi");

export interface StatusText {
  readonly key: string;
  readonly params?: Readonly<Record<string, string | number>>;
}

export function itemText(id: StatusItemId, values: StatusValues): StatusText {
  const key = `resume.status.item.${id}`;
  switch (id) {
    case "edit_rights":
      return { key, params: { doc: values.editDoc, tab: values.editTab } };
    case "main_version":
      return { key, params: { tab: values.mainTab } };
    case "words":
      return { key, params: { count: NUMBER.format(values.words) } };
    case "characters":
      return { key, params: { count: NUMBER.format(values.characters) } };
    case "paragraph":
      return {
        key,
        params: { paragraph: values.paragraph, total: values.paragraphs },
      };
    case "version":
      return {
        key: values.isMainVersion ? `${key}_main` : key,
        params: { version: values.version },
      };
    case "language":
      return { key, params: { language: values.language } };
    case "review":
      return { key, params: { count: values.reviewCount } };
    case "goal":
      return {
        key,
        params: {
          // Vượt dự kiến thì hiện đúng phần vượt (phiếu P-E56, ca 10).
          percent: Math.round((values.words / (values.goal ?? 1)) * 100),
        },
      };
    case "ideas":
      return { key, params: { count: values.ideas } };
    case "session":
      return { key, params: { minutes: values.sessionMinutes } };
    case "backup":
      return { key, params: { time: values.backupAt ?? "" } };
  }
}

// Số mục đầu tiên còn đứng được trên thanh; phần còn lại vào ⋯, từ cuối lên. `available` là chỗ còn lại sau
// những thứ luôn hiện. Mỗi mục tốn thêm một khe.
export function fitCount(
  widths: readonly number[],
  gap: number,
  available: number,
  moreWidth: number,
): number {
  const total = widths.reduce((sum, width) => sum + width + gap, 0);
  if (total <= available) return widths.length;
  let left = available - moreWidth - gap;
  let count = 0;
  for (const width of widths) {
    left -= width + gap;
    if (left < 0) break;
    count += 1;
  }
  return count;
}
