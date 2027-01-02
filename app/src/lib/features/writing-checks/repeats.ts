// Tìm từ và cụm từ lặp gần nhau (phiếu P-B98). Khoảng cách là hiệu số thứ tự tiếng, đếm xuyên đoạn.
import type { TextRange, Token } from "./tokens";

// Hai số của cụm từ chưa có trong `tham_so_mac_dinh.toml`.
export const PHRASE_WORDS = 3;
export const PHRASE_COUNT = 2;

// Một lần xuất hiện: thứ tự của tiếng đầu tiên và chỗ cần tô.
export interface Occurrence {
  readonly index: number;
  // Số tiếng của lần này.
  readonly length: number;
  readonly paragraphNo: number;
  readonly range: TextRange;
  // Từ lặp kèm tiếng bên cạnh, để biết là lặp thật hay không; cụm từ thì vắng.
  // Chỉ tính cho cụm được báo.
  readonly place?: () => string;
}

export interface Candidate {
  readonly key: string;
  readonly phrase: boolean;
  readonly occurrences: readonly Occurrence[];
}

const rangeOf = (first: Token, last: Token): TextRange => ({
  paragraphId: first.paragraph.id,
  start: first.start,
  end: last.end,
});

export const occurrenceOf = (first: Token, last: Token): Occurrence => ({
  index: first.index,
  length: last.index - first.index + 1,
  paragraphNo: first.paragraph.no,
  range: rangeOf(first, last),
});

// Hai tiếng chỉ cách nhau bằng khoảng trắng hoặc gạch nối («xa xa») là một lần.
const SPACE = 32;
const TOUCHING = /^[\s-]+$/u;

export const touches = (left: Token, right: Token | undefined): boolean =>
  right !== undefined &&
  left.sentence >= 0 &&
  left.sentence === right.sentence &&
  // Một dấu cách là ca thường gặp nhất, không cần cắt chuỗi.
  ((right.start === left.end + 1 &&
    left.paragraph.text.charCodeAt(left.end) === SPACE) ||
    TOUCHING.test(left.paragraph.text.slice(left.end, right.start)));

const repeatsPrevious = (previous: Token, token: Token | undefined) =>
  token !== undefined &&
  previous.key === token.key &&
  previous.paragraph === token.paragraph &&
  TOUCHING.test(token.paragraph.text.slice(previous.end, token.start));

const between = (first: Token, last: Token): string =>
  first.paragraph.text.slice(first.start, last.end);

// «thành phố», «trở thành»: ưu tiên tiếng sau, rồi tiếng trước; tiếng có nghĩa đứng trước hư từ và tên.
function placeOf(
  tokens: readonly Token[],
  from: number,
  to: number,
  functionWords: ReadonlySet<string>,
): string {
  const first = tokens[from];
  const last = tokens[to];
  const next = tokens[to + 1] as Token | undefined;
  const previous = tokens[from - 1] as Token | undefined;
  const after = next && touches(last, next) ? next : undefined;
  const before = previous && touches(previous, first) ? previous : undefined;
  if (after && (!functionWords.has(after.key) || !before))
    return between(first, after);
  if (before && (!functionWords.has(before.key) || !after))
    return between(before, last);
  return after ? between(first, after) : between(first, last);
}

// Các từ có từ `minimum` lần trở lên trong cả bài; chưa xét khoảng cách.
export function repeatedWords(
  tokens: readonly Token[],
  minimum: number,
  functionWords: ReadonlySet<string>,
): Candidate[] {
  const byKey = new Map<string, Occurrence[]>();
  for (let at = 0; at < tokens.length; at += 1) {
    const from = at;
    const first = tokens[from];
    let last = first;
    while (repeatsPrevious(last, tokens[at + 1])) {
      at += 1;
      last = tokens[at];
    }
    // Tiêu đề không thuộc câu nào nên không báo lặp.
    if (first.plain || first.sentence < 0) continue;
    const to = at;
    const occurrence = {
      ...occurrenceOf(first, last),
      place: () => placeOf(tokens, from, to, functionWords),
    };
    const known = byKey.get(first.key);
    if (known) known.push(occurrence);
    else byKey.set(first.key, [occurrence]);
  }
  return [...byKey]
    .filter(([, occurrences]) => occurrences.length >= minimum)
    .map(([key, occurrences]) => ({ key, phrase: false, occurrences }));
}

const sameSentence = (a: Token | undefined, b: Token | undefined): boolean =>
  a !== undefined &&
  b !== undefined &&
  a.sentence >= 0 &&
  a.sentence === b.sentence;

// Số tiếng giống nhau kể từ `a` và `b`, không ra khỏi câu và không để hai lần đè lên nhau.
function commonLength(tokens: readonly Token[], a: number, b: number): number {
  let length = 0;
  while (
    a + length < b &&
    b + length < tokens.length &&
    tokens[a + length].key === tokens[b + length].key &&
    sameSentence(tokens[a], tokens[a + length]) &&
    sameSentence(tokens[b], tokens[b + length])
  )
    length += 1;
  return length;
}

// Chạy ở mọi tiếng của bài nên nối thẳng, không dựng mảng.
const phraseKey = (tokens: readonly Token[], at: number, length: number) => {
  let key = tokens[at].key;
  const end = Math.min(at + length, tokens.length);
  for (let next = at + 1; next < end; next += 1) key += ` ${tokens[next].key}`;
  return key;
};

// Vị trí bắt đầu của mọi dãy ba tiếng trong cùng một câu, theo nội dung.
function phraseStarts(tokens: readonly Token[]): Map<string, number[]> {
  const starts = new Map<string, number[]>();
  for (let at = 0; at + PHRASE_WORDS <= tokens.length; at += 1) {
    if (!sameSentence(tokens[at], tokens[at + PHRASE_WORDS - 1])) continue;
    const key = phraseKey(tokens, at, PHRASE_WORDS);
    const known = starts.get(key);
    if (known) known.push(at);
    else starts.set(key, [at]);
  }
  return starts;
}

interface Phrase {
  readonly key: string;
  readonly at: number;
  readonly length: number;
}

// Các cụm dài nhất giống nhau ở hai chỗ trong khoảng, xếp dài trước.
function longestPhrases(
  tokens: readonly Token[],
  starts: ReadonlyMap<string, readonly number[]>,
  window: number,
): Phrase[] {
  const phrases = new Map<string, Phrase>();
  for (const positions of starts.values())
    for (let i = 0; i < positions.length; i += 1)
      for (let j = i + 1; j < positions.length; j += 1) {
        const a = positions[i];
        const b = positions[j];
        if (tokens[b].index - tokens[a].index > window) break;
        // Nới được sang trái thì cặp bắt đầu sớm hơn đã gồm cặp này.
        if (
          a > 0 &&
          tokens[a - 1].key === tokens[b - 1].key &&
          sameSentence(tokens[a - 1], tokens[a]) &&
          sameSentence(tokens[b - 1], tokens[b]) &&
          commonLength(tokens, a - 1, b - 1) > PHRASE_WORDS
        )
          continue;
        const length = commonLength(tokens, a, b);
        if (length < PHRASE_WORDS) continue;
        const words = tokens.slice(a, a + length);
        // Cụm toàn hư từ và tên, hay một tiếng láy lại, không phải cụm từ.
        if (words.every((token) => token.plain)) continue;
        if (words.every((token) => token.key === words[0].key)) continue;
        const key = phraseKey(tokens, a, length);
        if (!phrases.has(key)) phrases.set(key, { key, at: a, length });
      }
  return [...phrases.values()].sort(
    (a, b) => b.length - a.length || a.at - b.at,
  );
}

// Bỏ những lần đứng riêng, không có lần nào khác trong khoảng.
const withinReach = (
  tokens: readonly Token[],
  positions: readonly number[],
  window: number,
): number[] => {
  const near = (a: number | undefined, b: number | undefined) =>
    a !== undefined &&
    b !== undefined &&
    tokens[b].index - tokens[a].index <= window;
  return positions.filter(
    (at, i) => near(positions[i - 1], at) || near(at, positions[i + 1]),
  );
};

// Cụm ngắn chỉ tính những lần nằm ngoài cụm dài hơn đã nhận. Lần đứng riêng của cụm dài không che cụm ngắn.
export function repeatedPhrases(
  tokens: readonly Token[],
  window: number,
): Candidate[] {
  const starts = phraseStarts(tokens);
  const covered = new Uint8Array(tokens.length);
  const found: Candidate[] = [];
  for (const { key, at, length } of longestPhrases(tokens, starts, window)) {
    const positions: number[] = [];
    let free = 0;
    for (const start of starts.get(phraseKey(tokens, at, PHRASE_WORDS)) ?? []) {
      if (start < free || phraseKey(tokens, start, length) !== key) continue;
      if (!sameSentence(tokens[start], tokens[start + length - 1])) continue;
      if (covered[start] && covered[start + length - 1]) continue;
      free = start + length;
      positions.push(start);
    }
    const repeated = withinReach(tokens, positions, window);
    if (repeated.length < PHRASE_COUNT) continue;
    for (const start of repeated) covered.fill(1, start, start + length);
    found.push({
      key,
      phrase: true,
      occurrences: repeated.map((start) =>
        occurrenceOf(tokens[start], tokens[start + length - 1]),
      ),
    });
  }
  return found;
}

// Mọi lần của nơi này nằm trong các đoạn đã nhớ khi bỏ qua «Chỗ này» thì nơi này coi là đã bỏ.
const isDismissed = (
  place: readonly Occurrence[],
  dismissed: ReadonlySet<string>,
): boolean =>
  dismissed.size > 0 &&
  place.every(({ range }) => dismissed.has(range.paragraphId));

// Cụm nhiều lần nhất nằm gọn trong khoảng và chưa bị bỏ qua; bằng nhau thì lấy cụm đứng trước.
function densestCluster(
  occurrences: readonly Occurrence[],
  minimum: number,
  window: number,
  dismissed: ReadonlySet<string>,
): readonly [number, number] | null {
  let best: [number, number] | null = null;
  let end = 0;
  for (let start = 0; start < occurrences.length; start += 1) {
    while (
      end < occurrences.length &&
      occurrences[end].index - occurrences[start].index <= window
    )
      end += 1;
    const count = end - start;
    if (count < minimum || (best && count <= best[1] - best[0])) continue;
    if (isDismissed(occurrences.slice(start, end), dismissed)) continue;
    best = [start, end];
  }
  return best;
}

// Số nơi lặp, lấy lần lượt từ đầu và không đè lên nhau.
function countPlaces(
  occurrences: readonly Occurrence[],
  minimum: number,
  window: number,
  dismissed: ReadonlySet<string>,
): number {
  let count = 0;
  let start = 0;
  while (start + minimum <= occurrences.length) {
    let end = start;
    while (
      end < occurrences.length &&
      occurrences[end].index - occurrences[start].index <= window
    )
      end += 1;
    if (
      end - start < minimum ||
      isDismissed(occurrences.slice(start, end), dismissed)
    ) {
      start += 1;
      continue;
    }
    count += 1;
    start = end;
  }
  return count;
}

export interface RepeatPlaces {
  // Nơi được báo.
  readonly shown: readonly Occurrence[];
  // Số nơi khác, trước và sau nơi được báo (phiếu P-G95).
  readonly others: number;
}

// `dismissed` là các đoạn đã nhớ khi bỏ qua «Chỗ này». Null khi không còn nơi nào để báo.
export function repeatPlaces(
  occurrences: readonly Occurrence[],
  minimum: number,
  window: number,
  dismissed: ReadonlySet<string>,
): RepeatPlaces | null {
  const best = densestCluster(occurrences, minimum, window, dismissed);
  if (!best) return null;
  const count = (rest: readonly Occurrence[]) =>
    countPlaces(rest, minimum, window, dismissed);
  return {
    shown: occurrences.slice(...best),
    others:
      count(occurrences.slice(0, best[0])) + count(occurrences.slice(best[1])),
  };
}

// Số tiếng của đoạn ngắn nhất đủ số lần báo.
export const tightestSpan = (
  occurrences: readonly Occurrence[],
  minimum: number,
): number =>
  occurrences
    .slice(minimum - 1)
    .reduce(
      (least, { index }, at) => Math.min(least, index - occurrences[at].index),
      Infinity,
    );

// Các lần thuộc một nơi đủ số lần báo, kể cả nơi đã bỏ qua.
export function closeOccurrences(
  occurrences: readonly Occurrence[],
  minimum: number,
  window: number,
): Occurrence[] {
  const close = new Set<Occurrence>();
  for (let at = 0; at + minimum <= occurrences.length; at += 1) {
    const own = occurrences.slice(at, at + minimum);
    if (own[minimum - 1].index - own[0].index <= window)
      for (const occurrence of own) close.add(occurrence);
  }
  return [...close];
}
