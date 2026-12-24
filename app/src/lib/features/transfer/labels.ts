// Chữ dựng từ dữ liệu của màn nhập gói và xuất Markdown (phiếu P-B85).
import { t } from "../../i18n/translate";
import type { ImportItem } from "./transfer";

const CLOCK = new Intl.DateTimeFormat("vi", {
  hour: "2-digit",
  minute: "2-digit",
  hourCycle: "h23",
});

function day(date: Date): string {
  const pad = (value: number) => String(value).padStart(2, "0");
  return `${pad(date.getDate())}/${pad(date.getMonth() + 1)}`;
}

export function dayAndClock(ms: number): string {
  const date = new Date(ms);
  return t("transfer.date.clock", {
    day: day(date),
    clock: CLOCK.format(date),
  });
}

// Trong ngày thì nêu giờ, ngày khác chỉ nêu ngày.
export function editedAt(ms: number, now = Date.now()): string {
  const date = new Date(ms);
  return date.toDateString() === new Date(now).toDateString()
    ? t("transfer.date.today", { clock: CLOCK.format(date) })
    : day(date);
}

export function itemKind(item: ImportItem): string {
  if (item.collides) return t("transfer.kind.collides");
  if (item.stories.length > 1)
    return t("transfer.kind.shared", {
      kind: t(`transfer.kind.${item.kind}`),
      stories: item.stories.join(", "),
    });
  return t(`transfer.kind.${item.kind}`);
}

export function itemDifference(item: ImportItem): string {
  if (item.collides) return t("transfer.difference.collides");
  if (item.stories.length === 2) return t("transfer.difference.two_stories");
  if (item.stories.length > 2)
    return t("transfer.difference.stories", { count: item.stories.length });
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
