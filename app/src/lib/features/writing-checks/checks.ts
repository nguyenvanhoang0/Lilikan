// Bộ tính của Kiểm tra trong lúc viết (phiếu P-B98): thuần dữ liệu, không đụng DOM. Mọi vị trí trả về tính trên
// chuỗi gốc của đoạn; chỉ khóa so khớp mới qua NFC và chữ thường, giữ dấu.
import { wordSpans } from "../../editor/word-count";
import { FUNCTION_WORDS } from "./function-words";
import type { CheckLanguage, CheckLimits } from "./limits";
import {
  findNames,
  markUnknownNames,
  type NameMatch,
  type NamedText,
} from "./names";
import {
  densestCluster,
  PHRASE_COUNT,
  repeatedPhrases,
  repeatedWords,
} from "./repeats";
import { sentenceSpans } from "./sentences";
import { PARAMS } from "../../types/gen/params";
import type { CheckKind } from "./check-items";
import {
  isCapital,
  wordKey,
  type CheckParagraph,
  type NumberedParagraph,
  type TextRange,
  type Token,
} from "./tokens";

export type RepeatScope = "here" | "doc" | "story";

// Một điều tác giả đã bỏ qua. `key` trùng `key` của dòng báo; `paragraphIds` chỉ có ở phạm vi «Chỗ này» của từ lặp.
export interface Dismissal {
  readonly key: string;
  readonly scope: RepeatScope;
  readonly paragraphIds?: readonly string[];
}

export interface RepeatFinding {
  readonly key: string;
  readonly text: string;
  readonly phrase: boolean;
  readonly count: number;
  // Số tiếng từ lần đầu tới lần cuối.
  readonly distance: number;
  readonly paragraphNos: readonly number[];
  readonly ranges: readonly TextRange[];
  // Từng chỗ kèm tiếng bên cạnh; trống với cụm từ.
  readonly places: readonly string[];
}

export type LengthKind = "sentence" | "paragraph" | "same_start";

export interface LengthFinding {
  readonly key: string;
  readonly kind: LengthKind;
  // Số tiếng; với câu liền mở đầu giống nhau là số câu.
  readonly count: number;
  readonly paragraphNo: number;
  // Mấy tiếng đầu câu, hoặc tiếng mở đầu chung.
  readonly excerpt: string;
  readonly ranges: readonly TextRange[];
}

export interface CheckTotals {
  readonly words: number;
  readonly characters: number;
  readonly sentences: number;
  readonly paragraphs: number;
  readonly averageSentence: number;
  readonly longestSentence: number;
  readonly averageParagraph: number;
  readonly longestParagraph: number;
}

export interface CheckReport {
  readonly totals: CheckTotals;
  readonly repeats: readonly RepeatFinding[];
  readonly lengths: readonly LengthFinding[];
  readonly names: readonly NameMatch[];
}

export interface CheckInput {
  readonly paragraphs: readonly CheckParagraph[];
  // Null khi ngôn ngữ chưa có bộ số: chỉ tính Lượng chữ và tên.
  readonly language: CheckLanguage | null;
  readonly limits: CheckLimits | null;
  readonly names?: readonly NamedText[];
  readonly dismissals?: readonly Dismissal[];
}

// Số tiếng đầu câu hiện ở dòng báo câu dài, theo A0.
const EXCERPT_WORDS = 6;
// Câu nhớ theo mấy tiếng mở đầu, nên sửa phần sau của câu không làm nó báo lại.
const SENTENCE_KEY_WORDS = 5;

interface Sentence {
  readonly paragraph: NumberedParagraph;
  readonly tokens: readonly Token[];
}

interface ParsedText {
  readonly paragraphs: readonly NumberedParagraph[];
  readonly tokens: readonly Token[];
  readonly byParagraph: ReadonlyMap<string, readonly Token[]>;
  readonly sentences: readonly Sentence[];
}

function parse(source: readonly CheckParagraph[]): ParsedText {
  const tokens: Token[] = [];
  const byParagraph = new Map<string, readonly Token[]>();
  const sentences: Sentence[] = [];
  let no = 0;
  const paragraphs = source.map((paragraph) => ({
    ...paragraph,
    no: paragraph.heading ? 0 : (no += 1),
  }));
  for (const paragraph of paragraphs) {
    const own = wordSpans(paragraph.text).map(({ start, end }, at): Token => ({
      key: wordKey(paragraph.text.slice(start, end)),
      index: tokens.length + at,
      start,
      end,
      paragraph,
      capital: isCapital(paragraph.text.slice(start, end)),
      sentence: -1,
      plain: false,
    }));
    if (!paragraph.heading) {
      let at = 0;
      for (const { end } of sentenceSpans(paragraph.text)) {
        const from = at;
        while (at < own.length && own[at].start < end) {
          own[at].sentence = sentences.length;
          at += 1;
        }
        // Dấu lửng đứng một mình không phải câu.
        if (at > from)
          sentences.push({ paragraph, tokens: own.slice(from, at) });
      }
    }
    for (const token of own) tokens.push(token);
    byParagraph.set(paragraph.id, own);
  }
  return { paragraphs, tokens, byParagraph, sentences };
}

function countCharacters(paragraphs: readonly CheckParagraph[]): number {
  let count = 0;
  for (const { text } of paragraphs)
    for (const character of text.normalize("NFC"))
      if (character !== "\n") count += 1;
  return count;
}

const average = (total: number, count: number): number =>
  count === 0 ? 0 : Math.round(total / count);

function totalsOf(parsed: ParsedText): CheckTotals {
  const bodies = parsed.paragraphs
    .filter(({ heading }) => !heading)
    .map(({ id }) => parsed.byParagraph.get(id)?.length ?? 0)
    .filter((words) => words > 0);
  const lengths = parsed.sentences.map(({ tokens }) => tokens.length);
  const bodyWords = bodies.reduce((sum, words) => sum + words, 0);
  const longest = (values: readonly number[]) =>
    values.reduce((most, value) => Math.max(most, value), 0);
  return {
    words: parsed.tokens.length,
    characters: countCharacters(parsed.paragraphs),
    sentences: lengths.length,
    paragraphs: bodies.length,
    averageSentence: average(bodyWords, lengths.length),
    longestSentence: longest(lengths),
    averageParagraph: average(bodyWords, bodies.length),
    longestParagraph: longest(bodies),
  };
}

const unique = <T>(values: readonly T[]): T[] => [...new Set(values)];

// Khóa lưu trong kho có độ dài tối đa: cụm từ dài hơn thì nhớ theo phần đầu.
export const repeatKey = (text: string): string =>
  [...`repeat:${text}`].slice(0, PARAMS.kiem_tra.bo_qua_khoa_toi_da).join("");

function repeatsOf(
  parsed: ParsedText,
  limits: CheckLimits,
  dismissals: readonly Dismissal[],
  functionWords: ReadonlySet<string>,
): RepeatFinding[] {
  const everywhere = new Set<string>();
  const here = new Map<string, Set<string>>();
  for (const { key, scope, paragraphIds = [] } of dismissals)
    if (scope === "here")
      here.set(key, new Set([...(here.get(key) ?? []), ...paragraphIds]));
    else everywhere.add(key);
  const candidates = [
    ...repeatedPhrases(parsed.tokens, limits.repeatWindow),
    ...repeatedWords(parsed.tokens, limits.repeatCount, functionWords),
  ];
  const findings: (RepeatFinding & { index: number })[] = [];
  for (const { key: text, phrase, occurrences } of candidates) {
    const key = repeatKey(text);
    if (everywhere.has(key)) continue;
    const cluster = densestCluster(
      occurrences,
      phrase ? PHRASE_COUNT : limits.repeatCount,
      limits.repeatWindow,
      here.get(key),
    );
    if (!cluster) continue;
    const index = cluster[0].index;
    findings.push({
      key,
      text,
      phrase,
      count: cluster.length,
      distance: cluster[cluster.length - 1].index - index,
      paragraphNos: unique(cluster.map(({ paragraphNo }) => paragraphNo)),
      ranges: cluster.map(({ range }) => range),
      places: cluster.flatMap(({ place }) => place?.() ?? []),
      index,
    });
  }
  findings.sort((a, b) => b.count - a.count || a.index - b.index);
  const seen = new Set<string>();
  return findings.filter(({ key }) => !seen.has(key) && seen.add(key));
}

const textOf = (tokens: readonly Token[]): string => {
  const [first] = tokens;
  return first.paragraph.text.slice(first.start, tokens[tokens.length - 1].end);
};

const rangeOf = (tokens: readonly Token[]): TextRange => ({
  paragraphId: tokens[0].paragraph.id,
  start: tokens[0].start,
  end: tokens[tokens.length - 1].end,
});

const longestFirst = (a: LengthFinding, b: LengthFinding): number =>
  b.count - a.count || a.paragraphNo - b.paragraphNo;

function longSentences(
  sentences: readonly Sentence[],
  over: number,
): LengthFinding[] {
  return sentences
    .filter(({ tokens }) => tokens.length > over)
    .map(({ paragraph, tokens }) => ({
      key: `sentence:${paragraph.id}:${tokens
        .slice(0, SENTENCE_KEY_WORDS)
        .map(({ key }) => key)
        .join(" ")}`,
      kind: "sentence" as const,
      count: tokens.length,
      paragraphNo: paragraph.no,
      excerpt: textOf(tokens.slice(0, EXCERPT_WORDS)),
      ranges: [rangeOf(tokens)],
    }))
    .sort(longestFirst);
}

function longParagraphs(parsed: ParsedText, over: number): LengthFinding[] {
  const findings: LengthFinding[] = [];
  for (const { id, no, heading } of parsed.paragraphs) {
    const tokens = parsed.byParagraph.get(id) ?? [];
    if (heading || tokens.length <= over) continue;
    findings.push({
      key: `paragraph:${id}`,
      kind: "paragraph",
      count: tokens.length,
      paragraphNo: no,
      excerpt: "",
      ranges: [rangeOf(tokens)],
    });
  }
  return findings.sort(longestFirst);
}

function sameStarts(
  sentences: readonly Sentence[],
  minimum: number,
): LengthFinding[] {
  const findings: LengthFinding[] = [];
  for (let from = 0; from < sentences.length;) {
    const { paragraph, tokens } = sentences[from];
    const [first] = tokens;
    let to = from + 1;
    while (
      sentences[to]?.paragraph === paragraph &&
      sentences[to].tokens[0].key === first.key
    )
      to += 1;
    if (to - from >= minimum)
      findings.push({
        key: `start:${paragraph.id}:${first.key}`,
        kind: "same_start",
        count: to - from,
        paragraphNo: paragraph.no,
        excerpt: textOf([first]),
        ranges: sentences
          .slice(from, to)
          .map((sentence) => rangeOf(sentence.tokens.slice(0, 1))),
      });
    from = to;
  }
  return findings;
}

// Hai chỗ khác nhau có thể cùng khóa (hai câu mở đầu y hệt trong một đoạn): bảng cần khóa không trùng.
function withUniqueKeys(findings: readonly LengthFinding[]): LengthFinding[] {
  const seen = new Map<string, number>();
  return findings.map((finding) => {
    const times = (seen.get(finding.key) ?? 0) + 1;
    seen.set(finding.key, times);
    return times === 1
      ? finding
      : { ...finding, key: `${finding.key}#${times}` };
  });
}

// Mọi chỗ cần tô của một dòng; undefined khi dòng đó không còn.
export function rangesOf(
  { repeats, lengths, names }: CheckReport,
  key: string,
): readonly TextRange[] | undefined {
  return (
    [...repeats, ...lengths].find((finding) => finding.key === key) ??
    names.find(({ id }) => id === key)
  )?.ranges;
}

const kindOf = ({ kind }: LengthFinding): CheckKind =>
  kind === "same_start" ? "same_start" : "long";

// Bỏ các loại báo tác giả đã tắt; các số ở Lượng chữ và số trung bình giữ nguyên.
export function withoutKinds(
  report: CheckReport,
  off: readonly CheckKind[],
): CheckReport {
  if (off.length === 0) return report;
  return {
    ...report,
    repeats: report.repeats.filter(
      ({ phrase }) => !off.includes(phrase ? "phrase_repeat" : "word_repeat"),
    ),
    lengths: report.lengths.filter((finding) => !off.includes(kindOf(finding))),
  };
}

export function checkText({
  paragraphs,
  language,
  limits,
  names = [],
  dismissals = [],
}: CheckInput): CheckReport {
  const parsed = parse(paragraphs);
  const matches = findNames(parsed.byParagraph.values(), names);
  const report = { totals: totalsOf(parsed), names: matches };
  if (!language || !limits) return { ...report, repeats: [], lengths: [] };
  const functionWords = FUNCTION_WORDS[language];
  for (const token of parsed.tokens)
    if (functionWords.has(token.key)) token.plain = true;
  markUnknownNames(
    parsed.tokens,
    parsed.sentences.map(({ tokens }) => tokens),
  );
  const dismissed = new Set(dismissals.map(({ key }) => key));
  return {
    ...report,
    repeats: repeatsOf(parsed, limits, dismissals, functionWords),
    lengths: withUniqueKeys([
      ...longSentences(parsed.sentences, limits.sentenceOver),
      ...longParagraphs(parsed, limits.paragraphOver),
      ...sameStarts(parsed.sentences, limits.sameStart),
    ]).filter(({ key }) => !dismissed.has(key)),
  };
}
