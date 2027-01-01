// Từ hai tiếng của bài tiếng Việt (phiếu P-F79): «cảm giác» lặp bốn lần là một điều cần xem, không phải hai.
import { occurrenceOf, touches, type Candidate } from "./repeats";
import type { Token } from "./tokens";

export interface PairCandidate extends Candidate {
  // Khóa của các tiếng có nghĩa; hư từ không bao giờ có dòng riêng để bỏ qua nên không kể.
  readonly parts: readonly string[];
}

// Hư từ mà mọi lần của một tiếng đều đứng cạnh; null khi có lần đứng cạnh tiếng khác.
interface Companion {
  readonly id: number;
  before: Token | null;
  after: Token | null;
  count: number;
}

// `joined[i]` là tiếng `i` liền với tiếng sau thành từ được. Tính một lần vì phải so chữ giữa hai tiếng.
function joinedToNext(tokens: readonly Token[]): Uint8Array {
  const joined = new Uint8Array(tokens.length);
  // Từ láy đã tính là một lần của chính tiếng đó.
  const inRun = new Uint8Array(tokens.length);
  for (let at = 0; at + 1 < tokens.length; at += 1) {
    const token = tokens[at];
    const next = tokens[at + 1];
    if (token.name || next.name || !touches(token, next)) continue;
    if (token.key === next.key) inRun[at] = inRun[at + 1] = 1;
    else if (!token.plain || !next.plain) joined[at] = 1;
  }
  for (let at = 0; at + 1 < tokens.length; at += 1)
    if (inRun[at] || inRun[at + 1]) joined[at] = 0;
  return joined;
}

function companionsOf(
  tokens: readonly Token[],
  joined: Uint8Array,
): (Companion | undefined)[] {
  const companions = new Map<string, Companion>();
  // Theo thứ tự tiếng, để lượt ghép không phải tra lại từng khóa.
  const byToken = new Array<Companion | undefined>(tokens.length);
  for (let at = 0; at < tokens.length; at += 1) {
    const token = tokens[at];
    if (token.plain || token.sentence < 0) continue;
    const before = joined[at - 1] ? tokens[at - 1] : null;
    const after = joined[at] ? tokens[at + 1] : null;
    const known = companions.get(token.key);
    if (!known) {
      const fresh = { id: companions.size, before, after, count: 1 };
      byToken[at] = fresh;
      companions.set(token.key, fresh);
      continue;
    }
    byToken[at] = known;
    known.count += 1;
    if (known.before?.key !== before?.key) known.before = null;
    if (known.after?.key !== after?.key) known.after = null;
  }
  return byToken;
}

// Hai tiếng có nghĩa liền nhau; hoặc một tiếng có nghĩa và hư từ mà mọi lần nó đều đi cùng. Hai bên đều là hư từ thì
// lấy bên trước: «không gian của» là «không gian». Chỉ xét cặp đủ `minimum` lần, hoặc `wanted` vì đã bỏ qua.
export function wordPairs(
  tokens: readonly Token[],
  minimum: number,
  wanted: ReadonlySet<string>,
): PairCandidate[] {
  const joined = joinedToNext(tokens);
  const companions = companionsOf(tokens, joined);
  const wantedWords = new Set([...wanted].flatMap((key) => key.split(" ")));
  // Tiếng gặp ít lần thì không cặp nào của nó đủ lần: bỏ sớm để không phải dựng khóa cho cả bài.
  const promising = (key: string, { count }: Companion): boolean =>
    count >= minimum || wantedWords.has(key);
  // Khóa bằng số, vì ghép chuỗi cho từng cặp chậm hẳn ở Chương dài.
  const size = tokens.length;
  const places = new Map<number, number[]>();
  for (let at = 0; at + 1 < tokens.length; at += 1) {
    if (!joined[at]) continue;
    const first = tokens[at];
    const last = tokens[at + 1];
    const left = companions[at];
    const right = companions[at + 1];
    if (left && !promising(first.key, left)) continue;
    if (right && !promising(last.key, right)) continue;
    let code: number;
    if (left && right) code = (left.id + 2) * size + right.id;
    else if (right && right.before?.key === first.key) code = right.id;
    else if (left && !left.before && left.after?.key === last.key)
      code = size + left.id;
    else continue;
    const known = places.get(code);
    if (known) known.push(at);
    else places.set(code, [at]);
  }
  const pairs: PairCandidate[] = [];
  for (const positions of places.values()) {
    const own = [tokens[positions[0]], tokens[positions[0] + 1]];
    const key = own.map((token) => token.key).join(" ");
    if (positions.length < minimum && !wanted.has(key)) continue;
    pairs.push({
      key,
      phrase: false,
      parts: own.filter(({ plain }) => !plain).map((token) => token.key),
      occurrences: positions.map((at) =>
        occurrenceOf(tokens[at], tokens[at + 1]),
      ),
    });
  }
  // Một tiếng chỉ thuộc một từ: từ gặp nhiều hơn nhận trước, bằng nhau thì từ đứng trước.
  return pairs.sort(
    (a, b) =>
      b.occurrences.length - a.occurrences.length ||
      a.occurrences[0].index - b.occurrences[0].index,
  );
}
