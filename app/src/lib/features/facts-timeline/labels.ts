// Chữ của màn Wiki × Timeline ghép từ dữ kiện (phiếu P-E24).
import { t } from "../../i18n/translate";
import {
  chapterIndex,
  isLost,
  type Bound,
  type ChapterColumn,
  type FactBoard,
  type FactItem,
  type FactRow,
  type ProfileItem,
  type Span,
} from "./facts";

const TYPES = ["character", "item", "place", "term"];

export function typeName(code: string): string {
  return t(`facts_timeline.type.${TYPES.includes(code) ? code : "other"}`);
}

export function chapterName(chapter: ChapterColumn | undefined): string {
  if (!chapter) return t("facts_timeline.bound.gone");
  return chapter.chapter_no === null
    ? chapter.title
    : t("facts_timeline.chapter.numbered", {
        no: chapter.chapter_no,
        title: chapter.title,
      });
}

export function attributeName(board: FactBoard, code: string): string {
  return board.attributes.find((item) => item.code === code)?.name ?? code;
}

export function factValue(fact: FactItem): string {
  return fact.value ?? t("facts_timeline.band.undetermined");
}

function boundText(board: FactBoard, bound: Bound, side: "start" | "end") {
  if (bound.mode !== "chapter")
    return t(`facts_timeline.range.${side}_${bound.mode}`);
  if (isLost(board, bound)) return t(`facts_timeline.range.${side}_gone`);
  return t(`facts_timeline.range.${side}_chapter`, {
    chapter: chapterName(board.chapters[chapterIndex(board, bound) ?? -1]),
  });
}

export function rangeText(board: FactBoard, fact: FactItem): string {
  return t("facts_timeline.range.joined", {
    start: boundText(board, fact.start, "start"),
    end: boundText(board, fact.end, "end"),
  });
}

// Chữ của một đoạn, chưa kèm dấu còn tiếp diễn.
export function spanText(span: Span): string {
  if (span.status === "empty") return t("facts_timeline.panel.empty");
  if (span.status === "conflict")
    return t("facts_timeline.band.conflict", {
      values: span.values.join(" / "),
    });
  if (span.status === "value") return span.values.join("");
  return span.reason === null || span.reason === "author_undecided"
    ? t("facts_timeline.band.undetermined")
    : t(`facts_timeline.band.undetermined_${span.reason}`);
}

export function bandText(span: Span): string {
  const text = spanText(span);
  return span.ongoing ? t("facts_timeline.band.ongoing", { text }) : text;
}

export function spanAt(row: FactRow, chapter: number): Span | undefined {
  return row.spans.find(({ from, to }) => from <= chapter && chapter < to);
}

// Câu đọc giao điểm của một trường.
export function sentence(
  board: FactBoard,
  profile: ProfileItem,
  row: FactRow,
  chapter: number,
): string {
  const span = spanAt(row, chapter);
  const status = span?.status ?? "empty";
  const key = status === "undetermined" ? `${status}_${span?.reason}` : status;
  return t(`facts_timeline.sentence.${key}`, {
    attribute: attributeName(board, row.attribute_code),
    profile: profile.title,
    chapter: chapterName(board.chapters[chapter]),
    value: span?.values.join("") ?? "",
    values: span?.values.join(", ") ?? "",
  });
}
