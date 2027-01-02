// Chữ dựng từ dữ liệu của màn nhập gói và xuất Markdown (phiếu P-B85).
import { t } from "../../i18n/translate";
import messages from "../../i18n/vi.json";
import type { AppError } from "../../types/gen/AppError";
import { unsupportedParts } from "../../bridge/unsupported-parts";
import own from "./vi.json";
import {
  takenKinds,
  type ExportResult,
  type ImportItem,
  type KindTotal,
} from "./transfer";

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

// Luôn có giờ: hai máy sửa cùng ngày mà thiếu giờ thì hai mốc trông như nhau (MD-363).
export function editedAt(ms: number, now = Date.now()): string {
  const date = new Date(ms);
  return date.toDateString() === new Date(now).toDateString()
    ? t("transfer.date.today", { clock: CLOCK.format(date) })
    : dayAndClock(ms, now);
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

// Câu riêng của lượt xuất gói; `null` thì dùng bảng lỗi chung (phiếu P-C50).
export function packageError(error: AppError): string | null {
  if (error.code === "input.too_large") return t("transfer.package.too_large");
  const parts = unsupportedParts(error);
  if (parts === null) return null;
  return parts.length > 0
    ? t("transfer.package.missing_part", { parts: parts.join(", ") })
    : t("transfer.package.missing_unknown");
}

// Loại mới của lõi mà màn chưa có tên thì gọi chung.
export function kindName(kind: string): string {
  const key = `transfer.kind.${kind}`;
  return t(Object.hasOwn(own, key) ? key : "transfer.kind.unknown");
}

// Loại là tên riêng của Lilikan, giữ chữ hoa ở giữa câu.
const PROPER_KINDS: ReadonlySet<string> = new Set([
  "story",
  "volume",
  "chapter",
  "tl_arc",
]);

// Tên loại đứng giữa câu hay sau số đếm: «12 hồ sơ», «2 Chương».
export function kindNoun(kind: string): string {
  const name = kindName(kind);
  return PROPER_KINDS.has(kind)
    ? name
    : name.charAt(0).toLocaleLowerCase("vi") + name.slice(1);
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
      t("transfer.import.kind_total", { count, kind: kindNoun(kind) }),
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

const LIST = new Intl.ListFormat("vi", { type: "conjunction" });

// Liệt kê ở đầu câu.
function listed(nouns: readonly string[]): string {
  const text = LIST.format(new Set(nouns));
  return text.charAt(0).toLocaleUpperCase("vi") + text.slice(1);
}

// Nhận mục Truyện, Quyển chỉ thay phần thiết lập: Chương bên trong là mục riêng.
const SETTINGS_KINDS: ReadonlySet<string> = new Set(["story", "volume"]);

// Hai câu nói bản trong kho ra sao khi nhận từ gói (phiếu P-F98). Trống khi không mục nào thuộc câu đó.
export function takeNotes(items: readonly ImportItem[]): {
  readonly kept: string | null;
  readonly replaced: string | null;
} {
  const { kept, replaced } = takenKinds(items);
  const profiles = ["wiki_profile", "idea"];
  // Hồ sơ và ý tưởng luôn đi cùng nhau trong câu, kể cả khi bảng chỉ có một loại.
  const named = replaced.some((kind) => profiles.includes(kind))
    ? [...profiles, ...replaced.filter((kind) => !profiles.includes(kind))]
    : replaced;
  return {
    kept:
      kept.length === 0
        ? null
        : replaced.length === 0
          ? t("transfer.import.note_kept")
          : t("transfer.import.note_kept_kinds", {
              kinds: listed(kept.map(kindNoun)),
            }),
    replaced:
      named.length === 0
        ? null
        : t("transfer.import.note_replaced", {
            kinds: listed(
              named.map((kind) =>
                SETTINGS_KINDS.has(kind)
                  ? t("transfer.import.settings_of", { kind: kindNoun(kind) })
                  : kindNoun(kind),
              ),
            ),
          }),
  };
}

const KEPT_SHOWN = 5;

// Câu kể tên các mục để nguyên như trong kho; trống khi không có mục nào.
export function keptSentence(titles: readonly string[]): string | null {
  if (titles.length === 0) return null;
  const names = titles.slice(0, KEPT_SHOWN).join(", ");
  const count = titles.length - KEPT_SHOWN;
  return count > 0
    ? t("transfer.import.result_kept_more", { names, count })
    : t("transfer.import.result_kept", { names });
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
