// Câu chữ của màn nhập bản thảo dựng từ dữ liệu (phiếu P-F66).
import { MAX_FIRST_CHAPTER } from "../../bridge/story-settings";
import { t } from "../../i18n/translate";
import type { AppError } from "../../types/gen/AppError";
import type { FileImportLoss } from "../../types/gen/FileImportLoss";
import type { FileImportSource } from "../../types/gen/FileImportSource";
import type { FileImportSplit } from "../../types/gen/FileImportSplit";
import type { ManuscriptRow, NumberChange } from "./manuscript";
import type { Placement } from "./manuscript-target";
import own from "./vi.json";

const KEY = "transfer.manuscript";
const NUMBER = new Intl.NumberFormat("vi-VN");

export const countText = (count: number): string => NUMBER.format(count);

const has = (key: string) => Object.hasOwn(own, key);

// Tên tệp bỏ đuôi: tên đề sẵn của Truyện mới, như lõi dùng khi nhập một tệp.
export function storyTitleOf(files: readonly FileImportSource[]): string {
  const [only] = files;
  if (files.length !== 1 || !only) return "";
  return fileName(only.path)
    .replace(/\.[^.]*$/u, "")
    .normalize("NFC");
}

const fileName = (path: string) =>
  path.split(/[\\/]/u).findLast(Boolean) ?? path;

export function filesText(files: readonly FileImportSource[]): string {
  return files.length === 1
    ? fileName(files[0]?.path ?? "")
    : t(`${KEY}.file_count`, { count: files.length });
}

export function splitName(split: FileImportSplit, files: number): string {
  switch (split.by) {
    case "heading":
      return t(`${KEY}.split.heading`, { level: split.level });
    case "whole":
      return t(`${KEY}.split.${files > 1 ? "whole_files" : "whole"}`);
    default:
      return t(`${KEY}.split.${split.by}`);
  }
}

const range = ([first, last]: readonly [number, number]) =>
  first === last ? String(first) : t(`${KEY}.chapter_range`, { first, last });

const LISTED = 5;

// Liệt kê vài mục đầu, còn lại nói số lượng.
function listed(items: readonly string[], more = "more"): string {
  const list = items.slice(0, LISTED).join(", ");
  const count = items.length - LISTED;
  return count > 0 ? t(`${KEY}.${more}`, { list, count }) : list;
}

// Vì sao các Chương không số này đứng cuối (ca 3e); `null` khi không có Chương nào.
export function unplacedNote(rows: readonly ManuscriptRow[]): string | null {
  return rows.length === 0
    ? null
    : t(`${KEY}.unplaced`, {
        count: countText(rows.length),
        list: listed(rows.map(rowTitle), "more_chapters"),
      });
}

// Số trong tệp và số trong Lilikan khác nhau ở đâu (ca 2c đến 2c5). Rỗng khi số giữ nguyên.
export function numberNotes(changes: readonly NumberChange[]): string[] {
  return changes.flatMap(({ volume, range: found, repeated, jumps, joined }) =>
    [
      found === null
        ? null
        : t(`${KEY}.${volume === null ? "numbers" : "numbers_volume"}`, {
            volume: (volume ?? 0) + 1,
            from: range(found.from),
            to: range(found.to),
          }),
      ...joined
        .slice(0, LISTED)
        .map(({ text, fewer }) =>
          t(`${KEY}.${fewer === 1 ? "joined_one" : "joined"}`, { text, fewer }),
        ),
      repeated.length === 0
        ? null
        : t(`${KEY}.repeated`, { list: listed(repeated.map(String)) }),
      jumps.length === 0
        ? null
        : t(`${KEY}.jumps`, {
            list: listed(
              jumps.map(({ from, to }) => t(`${KEY}.jump`, { from, to })),
            ),
          }),
    ].filter((note) => note !== null),
  );
}

// Các Chương đang có bị đẩy số khi chèn giữa; `null` khi không Chương nào đổi.
export function laterNote(
  { later }: Placement,
  imported: number,
): string | null {
  if (later === null || imported === 0) return null;
  const [first, last] = later;
  const name = (span: readonly [number, number]) =>
    t("library.chapter.number", { number: range(span) });
  return t(`${KEY}.later`, {
    from: name(later),
    to: name([first + imported, last + imported]),
  });
}

// Nhãn số ở đầu tên do app tự ghi lại, và mục bỏ chọn sẵn đã thấy ở danh sách: không phải thứ bị mất.
const NOT_LOST: ReadonlySet<string> = new Set(["number_label", "unselected"]);

export function lossTexts(losses: readonly FileImportLoss[]): string[] {
  return losses
    .filter(({ kind }) => !NOT_LOST.has(kind))
    .map(({ kind, count }) => {
      const key = `${KEY}.loss.${kind}`;
      return t(has(key) ? key : `${KEY}.loss.unknown`, {
        count: countText(count),
      });
    });
}

export function rowTitle({ title, chapter }: ManuscriptRow): string {
  if (title) return title;
  // Chỉ «Phần đầu» mới được lõi xếp sẵn vào Bản thảo.
  return t(
    chapter.kind === "draft" ? `${KEY}.front` : "library.chapter.untitled",
  );
}

export function rowPlace({ number, dropped, kind }: ManuscriptRow): string {
  if (dropped) return t(`${KEY}.note_dropped`);
  if (number !== null) return t("library.chapter.number", { number });
  return t(`${KEY}.note_${kind === "draft" ? "draft" : "unnumbered"}`);
}

export function submitText(chapters: number, drafts: number): string {
  if (chapters === 0)
    return drafts === 0
      ? t(`${KEY}.submit_none`)
      : t(`${KEY}.submit_drafts`, { drafts: countText(drafts) });
  return drafts === 0
    ? t(`${KEY}.submit`, { chapters: countText(chapters) })
    : t(`${KEY}.submit_both`, {
        chapters: countText(chapters),
        drafts: countText(drafts),
      });
}

const REASONS: Readonly<Record<string, string>> = {
  encrypted: "encrypted",
  legacy_doc: "legacy_doc",
  limit: "limit",
  wrong_format: "wrong_format",
  xml_depth: "wrong_format",
};

// Lý do lõi kèm trong `detail` của `io.unreadable`.
function unreadableReason({ detail }: AppError): string | undefined {
  try {
    const parsed: unknown = JSON.parse(detail ?? "null");
    if (typeof parsed === "object" && parsed !== null && "reason" in parsed)
      return REASONS[String(parsed.reason)];
  } catch {
    // `detail` có thể chỉ là chữ chẩn đoán.
  }
  return undefined;
}

// Câu riêng của màn cho lỗi đọc tệp và ghi vào kho; `null` thì dùng bảng lỗi chung.
export function manuscriptError(error: AppError): string | null {
  if (error.code === "io.legacy_encoding")
    return t(`${KEY}.error.legacy_encoding`);
  if (error.code === "io.unreadable") {
    const reason = unreadableReason(error);
    return reason === undefined ? null : t(`${KEY}.error.${reason}`);
  }
  if (error.code === "io.disk_full" || error.code === "db.disk_full")
    return t(`${KEY}.disk_full`);
  if (error.code === "notfound.archived" || error.code === "notfound.object")
    return t(`${KEY}.error.destination`);
  return null;
}

// Câu lỗi kèm tên tệp bị từ chối khi chọn nhiều tệp (ca 6c). Lõi chỉ trả vị trí, ở trường `files:<vị trí>`; `paths` là danh
// sách đã gửi, đúng thứ tự đó.
export function namingFile(
  message: string,
  { fields }: AppError,
  paths: readonly string[],
): string {
  const at = fields
    ?.map(({ field }) => /^files:(\d+)$/u.exec(field)?.[1])
    .find((found) => found !== undefined);
  const path = at === undefined ? undefined : paths[Number(at)];
  return path === undefined || paths.length < 2
    ? message
    : t(`${KEY}.error.in_file`, { file: fileName(path), message });
}

// Số của Chương đầu tiên: số nguyên từ 0, dấu chấm ngăn hàng nghìn cũng được. Sai thì `null`.
export function parseFirst(text: string): number | null {
  const trimmed = text.trim();
  if (!/^(?:\d+|\d{1,3}(?:\.\d{3})+)$/.test(trimmed)) return null;
  const number = Number(trimmed.replaceAll(".", ""));
  return number <= MAX_FIRST_CHAPTER ? number : null;
}
