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
  readonly confirmed: boolean;
}

function patternsByFirstWord(
  names: readonly NamedText[],
): Map<string, NamePattern[]> {
  const patterns = new Map<string, NamePattern[]>();
  for (const { id, texts, confirmed } of names)
    for (const text of texts) {
      const keys = wordSpans(text).map(({ start, end }) =>
        wordKey(text.slice(start, end)),
      );
      if (keys.length === 0) continue;
      const known = patterns.get(keys[0]) ?? [];
      patterns.set(keys[0], [...known, { id, keys, confirmed }]);
    }
  for (const list of patterns.values())
    list.sort((a, b) => b.keys.length - a.keys.length);
  return patterns;
}

const adjoining = (left: Token, right: Token): boolean =>
  left.paragraph.text.slice(left.end, right.start).trim() === "";

// Đánh dấu `plain` cho tiếng thuộc tên đã xác nhận.
export function findNames(
  paragraphs: Iterable<readonly Token[]>,
  names: readonly NamedText[],
): NameMatch[] {
  const patterns = patternsByFirstWord(names);
  const found = new Map<string, { paragraphNo: number; ranges: TextRange[] }>();
  if (patterns.size === 0) return [];
  for (const tokens of paragraphs)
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
      if (match.confirmed) for (const token of own) token.plain = true;
      const { paragraph, start } = own[0];
      const entry = found.get(match.id) ?? {
        paragraphNo: paragraph.no,
        ranges: [],
      };
      entry.ranges.push({
        paragraphId: paragraph.id,
        start,
        end: own[own.length - 1].end,
      });
      found.set(match.id, entry);
      at += own.length - 1;
    }
  return [...found].map(([id, entry]) => ({ id, ...entry }));
}
