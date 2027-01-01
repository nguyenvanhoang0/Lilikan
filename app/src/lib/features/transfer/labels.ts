// Chữ dựng từ dữ liệu của màn nhập gói và xuất Markdown (phiếu P-B85).
import { t } from "../../i18n/translate";
import messages from "../../i18n/vi.json";
import own from "./vi.json";
import type { ExportResult, ImportItem, KindTotal } from "./transfer";

const CLOCK = new Intl.DateTimeFormat("vi", {
  hour: "2-digit",
  minute: "2-digit",
  hourCycle: "h23",
});

function day(date: Date, now: number): string {
  const pad = (value: number) => String(value).padStart(2, "0");
  const short = `${pad(date.getDate())}/${pad(date.getMonth() + 1)}`;
  // Khác năm mà bỏ năm thì hai mốc sửa cùng ngày trông như một (HD-259).
  return date.getFullYear() === new Date(now).getFullYear()
    ? short
    : `${short}/${date.getFullYear()}`;
}

export function dayAndClock(ms: number, now = Date.now()): string {
  const date = new Date(ms);
  return t("transfer.date.clock", {
    day: day(date, now),
    clock: CLOCK.format(date),
  });
}

// Trong ngày thì nêu giờ, ngày khác chỉ nêu ngày.
export function editedAt(ms: number, now = Date.now()): string {
  const date = new Date(ms);
  return date.toDateString() === new Date(now).toDateString()
    ? t("transfer.date.today", { clock: CLOCK.format(date) })
    : day(date, now);
}

// Giờ công bố của gói trong danh sách: luôn có giờ, vì một ngày có thể có nhiều gói.
export function publishedAt(ms: number, now = Date.now()): string {
  const date = new Date(ms);
  const clock = `${date.getHours()}:${String(date.getMinutes()).padStart(2, "0")}`;
  return date.toDateString() === new Date(now).toDateString()
    ? t("transfer.import.found_today", { clock })
    : t("transfer.import.found_day", { clock, day: day(date, now) });
}

const SIZE = new Intl.NumberFormat("vi", { maximumFractionDigits: 1 });
const SIZE_UNITS = ["KB", "MB", "GB"] as const;

// Cỡ tệp theo cách tính của Windows (1.024); tệp nhỏ nhất ghi 1 KB.
export function fileSize(bytes: number): string {
  let value = Math.max(bytes / 1024, 1);
  let unit = 0;
  // So sau khi làm tròn, để không có «1.024 KB».
  while (value >= 1023.95 && unit < SIZE_UNITS.length - 1) {
    value /= 1024;
    unit += 1;
  }
  return `${SIZE.format(value)} ${SIZE_UNITS[unit]}`;
}

export function packageDone({ files, size_bytes = 0 }: ExportResult): string {
  return t("transfer.package.done", {
    file: files[0] ?? "",
    size: fileSize(size_bytes),
  });
}

// Loại mới của lõi mà màn chưa có tên thì gọi chung.
export function kindName(kind: string): string {
  const key = `transfer.kind.${kind}`;
  return t(Object.hasOwn(own, key) ? key : "transfer.kind.unknown");
}

export function fieldKindName(kind: string): string {
  const key = `transfer.field_kind.${kind}`;
  return Object.hasOwn(own, key) ? t(key) : kind;
}

// Phần của gói mà bản này chưa hiểu: tên mô-đun nếu biết, không thì mã.
export function partName(code: string): string {
  const key = `module.${code}`;
  return Object.hasOwn(messages, key) ? t(key) : code;
}

export function kindTotals(kinds: readonly KindTotal[]): string {
  return kinds
    .map(({ kind, count }) =>
      t("transfer.import.kind_total", { count, kind: kindName(kind) }),
    )
    .join(" · ");
}

export function itemKind(item: ImportItem): string {
  if (item.collides) return t("transfer.kind.collides");
  if (item.stories.length > 0)
    return t("transfer.kind.shared", {
      kind: kindName(item.kind),
      stories: item.stories.join(", "),
    });
  return kindName(item.kind);
}

// Sửa mục Dùng chung thì mọi Truyện đang dùng đều đổi theo.
export function itemImpact(item: ImportItem): string | null {
  if (item.collides || item.stories.length < 2) return null;
  return item.stories.length === 2
    ? t("transfer.difference.two_stories")
    : t("transfer.difference.stories", { count: item.stories.length });
}

export function itemDifference(item: ImportItem): string {
  if (item.collides) return t("transfer.difference.collides");
  if (item.edited)
    return t("transfer.difference.edited", {
      local: editedAt(item.edited.local),
      incoming: editedAt(item.edited.incoming),
    });
  return t("transfer.difference.content");
}

// Rút phần giữa của đường dẫn dài. Chép từ `features/settings/backup-text.ts` vì màn không được import màn khác.
export function middlePath(path: string): string {
  const segments = [
    ...new Intl.Segmenter("vi", { granularity: "grapheme" }).segment(path),
  ].map(({ segment }) => segment);
  const side = 18;
  return segments.length <= 2 * side + 1
    ? path
    : `${segments.slice(0, side).join("")}…${segments.slice(-side).join("")}`;
}
