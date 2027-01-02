// Câu chữ của các dòng ở mục Kiểm tra (phiếu P-B98).
import { t } from "../../i18n/translate";
import type { LengthFinding, RepeatFinding, RepeatScope } from "./checks";
import type { CheckLanguage } from "./limits";

const NUMBER = new Intl.NumberFormat("vi-VN");

export const formatNumber = (value: number): string => NUMBER.format(value);

// Tiếng Việt đếm tiếng, các ngôn ngữ khác đếm từ.
export const unitOf = (language: CheckLanguage | null): string =>
  t(language === "vi" ? "writing_checks.unit.vi" : "writing_checks.unit.word");

// «8–9», «1 và 3», «1–2, 4 và 6». Hai bên gạch có U+2060 để khoảng số không bị ngắt dòng.
export function paragraphList(numbers: readonly number[]): string {
  const runs: [number, number][] = [];
  for (const no of [...numbers].sort((a, b) => a - b)) {
    const run = runs.at(-1);
    if (run?.[1] === no - 1) run[1] = no;
    else runs.push([no, no]);
  }
  const parts = runs.map(([first, last]) =>
    first === last
      ? String(first)
      : t("writing_checks.paragraph.range", { first, last }),
  );
  const last = parts.pop() ?? "";
  return parts.length === 0
    ? last
    : t("writing_checks.paragraph.and", { list: parts.join(", "), last });
}

// Tên nhân vật có thể nằm rải khắp Chương; quá mấy cụm này thì chỉ ghi đoạn đầu và đoạn cuối.
const MAX_RUNS = 4;

export function paragraphSpan(numbers: readonly number[]): string {
  const breaks = numbers.filter(
    (no, index) => index > 0 && numbers[index - 1] !== no - 1,
  );
  const [first, last] = [numbers[0], numbers[numbers.length - 1]];
  return breaks.length < MAX_RUNS
    ? paragraphList(numbers)
    : t("writing_checks.paragraph.range", { first, last });
}

export interface RowText {
  readonly title: string;
  readonly detail: string;
}

export function repeatText(
  finding: RepeatFinding,
  unit: string,
  place: WritingPlace,
): RowText {
  const { text, count, distance, phrase, paragraphNos, others } = finding;
  const detail = t(
    phrase ? "writing_checks.repeat.phrase" : "writing_checks.repeat.word",
    { distance, unit, paragraphs: paragraphList(paragraphNos) },
  );
  return {
    title: t("writing_checks.repeat.title", { text, count }),
    detail:
      others > 0
        ? t(`writing_checks.repeat.others_${place}`, { detail, count: others })
        : detail,
  };
}

export function lengthText(
  finding: LengthFinding,
  unit: string,
  // Ngưỡng của đoạn dài.
  over: number,
): RowText {
  const { kind, count, excerpt, paragraphNo } = finding;
  const params = { count, unit, excerpt, paragraph: paragraphNo, over };
  return {
    title: t(`writing_checks.length.${kind}`, params),
    detail: t(`writing_checks.length.${kind}_detail`, params),
  };
}

export type WritingPlace = "chapter" | "draft";

// Bản thảo độc lập không thuộc Truyện nào nên không có «Cả Truyện».
export const scopesOf = (place: WritingPlace): readonly RepeatScope[] =>
  place === "chapter" ? ["here", "doc", "story"] : ["here", "doc"];

export const scopeLabel = (scope: RepeatScope, place: WritingPlace): string =>
  t(
    scope === "doc"
      ? `writing_checks.scope.${place}`
      : `writing_checks.scope.${scope}`,
  );
