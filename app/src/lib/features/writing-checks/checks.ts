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
import { wordPairs } from "./pairs";
import {
  closeOccurrences,
  PHRASE_COUNT,
  repeatedPhrases,
  repeatedWords,
  repeatPlaces,
  tightestSpan,
  type Candidate,
  type Occurrence,
} from "./repeats";
import { sentenceSpans } from "./sentences";
import { PARAMS } from "../../types/gen/params";
import type { CheckKind } from "./check-items";
import { readDismissalKey } from "./dismissal-key";
import {
  isCapital,
  plainWord,
  wordKey,
  type CheckParagraph,
  type NumberedParagraph,
  type TextRange,
  type Token,
} from "./tokens";

export type RepeatScope = "here" | "doc" | "story";

// Một điều tác giả đã bỏ qua. `key` là khóa của dòng báo, câu dài và đoạn dài có thêm số tiếng ở đuôi (xem
// `dismissal-key.ts`); `paragraphIds` chỉ có ở phạm vi «Chỗ này» của từ lặp.
export interface Dismissal {
  readonly key: string;
  readonly scope: RepeatScope;
  readonly paragraphIds?: readonly string[];
}

export interface RepeatFinding {
  readonly key: string;
  // Viết như ở lần đầu của nơi này; khóa thì đã quy cách đặt dấu thanh.
  readonly text: string;
  readonly phrase: boolean;
  readonly count: number;
  // Số tiếng từ lần đầu tới lần cuối.
  readonly distance: number;
  readonly paragraphNos: readonly number[];
  readonly ranges: readonly TextRange[];
  // Từng chỗ kèm tiếng bên cạnh; trống với cụm từ.
  readonly places: readonly string[];
  // Số nơi khác trong bài cũng đủ số lần báo (phiếu P-G95).
  readonly others: number;
  // Số nơi còn lại nếu bỏ qua «Chỗ này»; một đoạn có thể chứa vài nơi.
  readonly leftIfDismissed: number;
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
  // Số dòng khác đang báo cùng một khóa gốc trong đoạn, ví dụ cụm «Anh …» thứ hai và thứ ba (phiếu P-C50).
  readonly others: number;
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
  // Số lượt bỏ qua đang che một chỗ của chính bài này (phiếu P-G95).
  readonly muted: { readonly repeats: number; readonly lengths: number };
}

export interface CheckInput {
  readonly paragraphs: readonly CheckParagraph[];
  // Null khi ngôn ngữ chưa có bộ số: chỉ tính Lượng chữ và tên.
  readonly language: CheckLanguage | null;
  readonly limits: CheckLimits | null;
  readonly names?: readonly NamedText[];
  readonly dismissals?: readonly Dismissal[];
  // Loại báo tác giả đã tắt: cụm từ đã tắt thì không che các tiếng của nó.
  readonly off?: readonly CheckKind[];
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
  // Bài dài dùng lại ít chữ, nên mỗi chữ chỉ tạo khóa một lần.
  const keys = new Map<string, string>();
  const keyOf = (word: string): string => {
    let key = keys.get(word);
    if (key === undefined) keys.set(word, (key = wordKey(word)));
    return key;
  };
  let no = 0;
  const paragraphs = source.map((paragraph) => ({
    ...paragraph,
    no: paragraph.heading ? 0 : (no += 1),
  }));
  for (const paragraph of paragraphs) {
    const own = wordSpans(paragraph.text).map(({ start, end }, at): Token => ({
      key: keyOf(paragraph.text.slice(start, end)),
      index: tokens.length + at,
      start,
      end,
      paragraph,
      capital: isCapital(paragraph.text.slice(start, end)),
      sentence: -1,
      plain: false,
      name: false,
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
const REPEAT = "repeat:";
export const repeatKey = (text: string): string => {
  const limit = PARAMS.kiem_tra.bo_qua_khoa_toi_da;
  const key = REPEAT + text;
  // Số ký tự không bao giờ quá độ dài chuỗi: khóa ngắn, tức gần như mọi khóa, không phải tách.
  return key.length <= limit ? key : [...key].slice(0, limit).join("");
};

// Điều đã bỏ qua: khóa bỏ ở cả bài, và các đoạn đã bỏ của từng khóa «Chỗ này».
const NOTHING: ReadonlySet<string> = new Set();

class DismissedWords {
  readonly #everywhere = new Set<string>();
  readonly #here = new Map<string, Set<string>>();
  readonly #rows: readonly (Dismissal & { readonly row: string })[];

  constructor(dismissals: readonly Dismissal[]) {
    this.#rows = dismissals.map((dismissal) => ({
      ...dismissal,
      row: readDismissalKey(dismissal.key).row,
    }));
    for (const { row: key, scope, paragraphIds = [] } of this.#rows)
      if (scope === "here")
        this.#here.set(
          key,
          new Set([...(this.#here.get(key) ?? []), ...paragraphIds]),
        );
      else this.#everywhere.add(key);
  }

  // Bỏ mọi tiếng của một từ hai tiếng cũng là bỏ từ đó, ở những đoạn mà các tiếng cùng bị bỏ.
  everywhere(text: string, parts: readonly string[] = []): boolean {
    if (this.#everywhere.size === 0) return false;
    return (
      this.#everywhere.has(repeatKey(text)) ||
      (parts.length > 0 && parts.every((part) => this.everywhere(part)))
    );
  }

  here(text: string, parts: readonly string[] = []): ReadonlySet<string> {
    if (this.#here.size === 0) return NOTHING;
    const own = this.#here.get(repeatKey(text)) ?? NOTHING;
    const shared = parts
      .flatMap((part) => [...this.here(part)])
      .filter((paragraph) =>
        parts.every(
          (part) => this.everywhere(part) || this.here(part).has(paragraph),
        ),
      );
    return shared.length === 0 ? own : new Set([...own, ...shared]);
  }

  // Các lượt làm từ này bị bỏ ở những đoạn `paragraphs`.
  hiding(
    text: string,
    parts: readonly string[],
    paragraphs: ReadonlySet<string>,
  ): Dismissal[] {
    const key = repeatKey(text);
    const own = this.#rows.filter(
      ({ row, scope, paragraphIds = [] }) =>
        row === key &&
        (scope !== "here" || paragraphIds.some((id) => paragraphs.has(id))),
    );
    return own.length > 0
      ? own
      : parts.flatMap((part) => this.hiding(part, [], paragraphs));
  }

  // Từ hai tiếng đã bỏ qua: vẫn che hai tiếng của nó khi không còn đủ số lần báo.
  get pairs(): ReadonlySet<string> {
    return new Set(
      [...this.#everywhere, ...this.#here.keys()]
        .filter((key) => key.startsWith(REPEAT))
        .map((key) => key.slice(REPEAT.length))
        .filter((text) => text.split(" ").length === 2),
    );
  }
}

const paragraphsOf = (occurrences: readonly Occurrence[]): Set<string> =>
  new Set(occurrences.map(({ range }) => range.paragraphId));

// Trong nhóm từ, chỗ lặp sát nhau nhất đứng đầu (phiếu P-G95): từ lặp thưa phần lớn là các từ ghép khác nhau.
interface RankedFinding extends RepeatFinding {
  readonly index: number;
  readonly tightest: number;
}

const byNeed = (a: RankedFinding, b: RankedFinding): number =>
  Number(b.phrase) - Number(a.phrase) ||
  (a.phrase ? 0 : a.tightest - b.tightest) ||
  b.count - a.count ||
  a.index - b.index;

function repeatsOf(
  parsed: ParsedText,
  language: CheckLanguage,
  limits: CheckLimits,
  dismissals: readonly Dismissal[],
  off: readonly CheckKind[],
): { findings: RepeatFinding[]; muted: number } {
  const { tokens } = parsed;
  const { repeatCount, repeatWindow } = limits;
  const dismissed = new DismissedWords(dismissals);
  const findings: RankedFinding[] = [];
  // Các lượt bỏ qua đã che một nơi đủ số lần báo, và lượt che của từng tiếng.
  const muting = new Set<Dismissal>();
  const mutedBy = new Map<number, readonly Dismissal[]>();
  // Tiếng đã thuộc một cụm hay từ hai tiếng đang báo hoặc đã bỏ qua thì không báo riêng.
  const covered = new Uint8Array(tokens.length);
  const report = (
    candidate: Candidate,
    minimum: number,
    parts?: readonly string[],
  ): void => {
    const { key, phrase, occurrences } = candidate;
    const cover = (own: readonly Occurrence[]) => {
      for (const { index, length } of own)
        covered.fill(1, index, index + length);
    };
    const mute = (own: readonly Occurrence[]) => {
      if (own.length === 0) return;
      cover(own);
      const rows = dismissed.hiding(key, parts ?? [], paragraphsOf(own));
      for (const { index, length } of own)
        for (let at = index; at < index + length; at += 1)
          mutedBy.set(at, rows);
      const hidden = new Set(own);
      const close = closeOccurrences(occurrences, minimum, repeatWindow).filter(
        (occurrence) => hidden.has(occurrence),
      );
      if (close.length > 0)
        for (const row of dismissed.hiding(
          key,
          parts ?? [],
          paragraphsOf(close),
        ))
          muting.add(row);
    };
    if (dismissed.everywhere(key, parts)) {
      mute(occurrences);
      return;
    }
    const here = dismissed.here(key, parts);
    const places = repeatPlaces(occurrences, minimum, repeatWindow, here);
    if (!places) {
      mute(occurrences.filter(({ range }) => here.has(range.paragraphId)));
      return;
    }
    cover(occurrences);
    const { shown: cluster, others } = places;
    const index = cluster[0].index;
    const rest = repeatPlaces(
      occurrences,
      minimum,
      repeatWindow,
      new Set([...here, ...paragraphsOf(cluster)]),
    );
    findings.push({
      key: repeatKey(key),
      text: tokens
        .slice(index, index + key.split(" ").length)
        .map(({ paragraph, start, end }) =>
          plainWord(paragraph.text.slice(start, end)),
        )
        .join(" "),
      phrase,
      count: cluster.length,
      distance: cluster[cluster.length - 1].index - index,
      paragraphNos: unique(cluster.map(({ paragraphNo }) => paragraphNo)),
      ranges: cluster.map(({ range }) => range),
      places: cluster.flatMap(({ place }) => place?.() ?? []),
      others,
      leftIfDismissed: rest ? rest.others + 1 : 0,
      index,
      tightest: tightestSpan(cluster, minimum),
    });
  };

  if (!off.includes("phrase_repeat"))
    for (const phrase of repeatedPhrases(tokens, repeatWindow))
      report(phrase, PHRASE_COUNT);
  if (language === "vi")
    for (const pair of wordPairs(tokens, repeatCount, dismissed.pairs)) {
      const free = pair.occurrences.filter(
        ({ index }) => !covered[index] && !covered[index + 1],
      );
      report({ ...pair, occurrences: free }, repeatCount, pair.parts);
    }
  for (const word of repeatedWords(
    tokens,
    repeatCount,
    FUNCTION_WORDS[language],
  )) {
    const free = word.occurrences.filter(({ index, length }) => {
      for (let at = index; at < index + length; at += 1)
        if (!covered[at]) return true;
      return false;
    });
    if (free.length >= repeatCount)
      report({ ...word, occurrences: free }, repeatCount);
    if (mutedBy.size === 0 || free.length === word.occurrences.length) continue;
    // Tiếng đủ lần chỉ vì các lần nằm trong từ ghép đã bỏ qua: lượt bỏ qua đó cũng đang che một chỗ.
    const open = new Set(free);
    const close = closeOccurrences(
      word.occurrences.filter(
        (occurrence) => open.has(occurrence) || mutedBy.has(occurrence.index),
      ),
      repeatCount,
      repeatWindow,
    );
    for (const occurrence of close)
      if (!open.has(occurrence))
        for (const row of mutedBy.get(occurrence.index) ?? []) muting.add(row);
  }
  findings.sort(byNeed);
  const seen = new Set<string>();
  return {
    findings: findings.filter(({ key }) => !seen.has(key) && seen.add(key)),
    muted: muting.size,
  };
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

type FoundLength = Omit<LengthFinding, "others">;

const longestFirst = (a: FoundLength, b: FoundLength): number =>
  b.count - a.count || a.paragraphNo - b.paragraphNo;

function longSentences(
  sentences: readonly Sentence[],
  over: number,
): FoundLength[] {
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

function longParagraphs(parsed: ParsedText, over: number): FoundLength[] {
  const findings: FoundLength[] = [];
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
): FoundLength[] {
  const findings: FoundLength[] = [];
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
function withUniqueKeys(
  findings: readonly FoundLength[],
): { readonly base: string; readonly finding: FoundLength }[] {
  const seen = new Map<string, number>();
  return findings.map((finding) => {
    const base = finding.key;
    const times = (seen.get(base) ?? 0) + 1;
    seen.set(base, times);
    return {
      base,
      finding: times === 1 ? finding : { ...finding, key: `${base}#${times}` },
    };
  });
}

// Câu, đoạn đã bỏ qua thì im tới khi dài thêm quá một ngưỡng nữa so với lúc đó (phiếu P-G95).
function splitMuted(
  lengths: ReturnType<typeof withUniqueKeys>,
  dismissals: readonly Dismissal[],
  limits: CheckLimits,
): { open: LengthFinding[]; muted: FoundLength[] } {
  const wordsAt = new Map<string, number>();
  for (const { key } of dismissals) {
    const { row, words } = readDismissalKey(key);
    wordsAt.set(row, Math.max(words, wordsAt.get(row) ?? 0));
  }
  const room = {
    sentence: limits.sentenceOver,
    paragraph: limits.paragraphOver,
    // Lượt bỏ qua của loại này không ghi số.
    same_start: 0,
  };
  const open: typeof lengths = [];
  const muted: FoundLength[] = [];
  for (const { base, finding } of lengths) {
    const words = wordsAt.get(finding.key);
    const quiet =
      words !== undefined && finding.count - words <= room[finding.kind];
    if (quiet) muted.push(finding);
    else open.push({ base, finding });
  }
  return {
    open: open.map(({ base, finding }) => ({
      ...finding,
      others: open.filter((other) => other.base === base).length - 1,
    })),
    muted,
  };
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

const kindOf = ({ kind }: FoundLength): CheckKind =>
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
  off = [],
}: CheckInput): CheckReport {
  const parsed = parse(paragraphs);
  const matches = findNames(parsed.byParagraph.values(), names);
  const report = { totals: totalsOf(parsed), names: matches };
  if (!language || !limits)
    return {
      ...report,
      repeats: [],
      lengths: [],
      muted: { repeats: 0, lengths: 0 },
    };
  const functionWords = FUNCTION_WORDS[language];
  for (const token of parsed.tokens)
    if (functionWords.has(token.key)) token.plain = true;
  markUnknownNames(
    parsed.tokens,
    parsed.sentences.map(({ tokens }) => tokens),
  );
  const repeats = repeatsOf(parsed, language, limits, dismissals, off);
  const lengths = splitMuted(
    withUniqueKeys([
      ...longSentences(parsed.sentences, limits.sentenceOver),
      ...longParagraphs(parsed, limits.paragraphOver),
      ...sameStarts(parsed.sentences, limits.sameStart),
    ]),
    dismissals,
    limits,
  );
  return {
    ...report,
    repeats: repeats.findings,
    lengths: lengths.open,
    muted: {
      repeats: repeats.muted,
      lengths: lengths.muted.filter((finding) => !off.includes(kindOf(finding)))
        .length,
    },
  };
}
