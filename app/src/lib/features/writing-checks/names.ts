// Tìm tên và bí danh Wiki trong bài (phiếu P-B98), lấy tên dài nhất khớp tại mỗi chỗ.
import { wordSpans } from "../../editor/word-count";
import { wordKey, type TextRange, type Token } from "./tokens";

export interface NamedText {
  // Hồ sơ, hoặc đề xuất gắn chưa xác nhận.
  readonly id: string;
  readonly texts: readonly string[];
  // Tên chưa xác nhận vẫn tính là từ thường khi tìm từ lặp.
  readonly confirmed: boolean;
}

export interface NameMatch {
  readonly id: string;
  readonly paragraphNo: number;
  readonly ranges: readonly TextRange[];
}

interface NamePattern {
  readonly id: string;
  readonly keys: readonly string[];
}

function patternsByFirstWord(
  names: readonly NamedText[],
): Map<string, NamePattern[]> {
  const patterns = new Map<string, NamePattern[]>();
  for (const { id, texts } of names)
    for (const text of texts) {
      const keys = wordSpans(text).map(({ start, end }) =>
        wordKey(text.slice(start, end)),
      );
      if (keys.length === 0) continue;
      const known = patterns.get(keys[0]) ?? [];
      patterns.set(keys[0], [...known, { id, keys }]);
    }
  for (const list of patterns.values())
    list.sort((a, b) => b.keys.length - a.keys.length);
  return patterns;
}

const adjoining = (left: Token, right: Token): boolean =>
  left.paragraph.text.slice(left.end, right.start).trim() === "";

interface NamePlace {
  readonly id: string;
  readonly tokens: readonly Token[];
}

// Mọi chỗ có tên trong một đoạn, không đè lên nhau; `accepts` loại chỗ không dùng.
function placesIn(
  tokens: readonly Token[],
  patterns: ReadonlyMap<string, readonly NamePattern[]>,
  accepts: (own: readonly Token[]) => boolean = () => true,
): NamePlace[] {
  const places: NamePlace[] = [];
  for (let at = 0; at < tokens.length; at += 1) {
    const match = patterns.get(tokens[at].key)?.find(({ keys }) =>
      keys.every((key, step) => {
        const token = tokens[at + step] as Token | undefined;
        return (
          token?.key === key &&
          (step === 0 || adjoining(tokens[at + step - 1], token))
        );
      }),
    );
    if (!match) continue;
    const own = tokens.slice(at, at + match.keys.length);
    if (!accepts(own)) continue;
    places.push({ id: match.id, tokens: own });
    at += own.length - 1;
  }
  return places;
}

// Đánh dấu `plain` cho tiếng thuộc tên đã xác nhận. Tên chờ xác nhận tìm ở lượt riêng nên không che tên đã xác nhận;
// chỗ nằm trọn trong một tên đã xác nhận thì không còn là tên chờ.
export function findNames(
  paragraphs: Iterable<readonly Token[]>,
  names: readonly NamedText[],
): NameMatch[] {
  if (names.length === 0) return [];
  const confirmed = patternsByFirstWord(names.filter((name) => name.confirmed));
  const pending = patternsByFirstWord(names.filter((name) => !name.confirmed));
  const found = new Map<string, { paragraphNo: number; ranges: TextRange[] }>();
  for (const tokens of paragraphs) {
    const known = placesIn(tokens, confirmed);
    const placeOf = new Map<Token, NamePlace>();
    for (const place of known)
      for (const token of place.tokens) {
        token.plain = true;
        placeOf.set(token, place);
      }
    const waiting = placesIn(tokens, pending, (own) => {
      const place = placeOf.get(own[0]);
      return !place || own.some((token) => placeOf.get(token) !== place);
    });
    for (const { id, tokens: own } of [...known, ...waiting]) {
      const { paragraph, start } = own[0];
      const entry = found.get(id) ?? { paragraphNo: paragraph.no, ranges: [] };
      entry.ranges.push({
        paragraphId: paragraph.id,
        start,
        end: own[own.length - 1].end,
      });
      found.set(id, entry);
    }
  }
  return [...found].map(([id, entry]) => ({ id, ...entry }));
}
