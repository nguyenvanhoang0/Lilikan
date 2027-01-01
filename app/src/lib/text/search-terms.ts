// Tìm bằng vài từ rời nhau cho cầu mẫu và trang mẫu của Ý tưởng (phiếu P-G02), cùng luật với `split_terms` và
// `search_objects` ở lõi. Màn thật tìm ở lõi. Hai bên chạy chung ca ở `app/tests/support/idea-search-cases.json`.
import { foldVi } from "./fold-vi";
import { placeTones } from "./tone-placement";

// Loại ký tự mà chỉ mục coi là chữ, kèm dấu kết hợp đi liền sau.
const WORDS = /[\p{L}\p{N}\p{Co}][\p{L}\p{N}\p{Co}\p{Mn}\p{Mc}]*/gu;

const words = (text: string) => text.normalize("NFC").match(WORDS) ?? [];

const withAccents = (word: string) =>
  placeTones([...word])
    .letters.join("")
    .toLowerCase();

// Các từ và các cụm trong `"…"`. Dấu nháy thiếu một bên là dấu câu thường.
function splitTerms(query: string): string[][] {
  const parts = query.split('"');
  return parts
    .flatMap((part, at) =>
      at % 2 === 1 && at + 1 < parts.length
        ? [words(part)]
        : words(part).map((word) => [word]),
    )
    .filter((term) => term.length > 0);
}

export interface TermSearch {
  // Có dấu hay không xét theo cả ô.
  readonly plain: boolean;
  readonly terms: readonly string[];
}

export function parseSearch(query: string): TermSearch {
  const plain = foldVi(query) === query.normalize("NFC").toLowerCase();
  return { plain, terms: splitTerms(query).map((term) => key(term, plain)) };
}

// Khoảng trắng hai đầu để chỉ khớp trọn từ, như chỉ mục.
const key = (list: readonly string[], plain: boolean) =>
  ` ${list.map(plain ? foldVi : withAccents).join(" ")} `;

export const searchKeys = (parts: readonly string[], plain: boolean) =>
  parts.map((part) => key(words(part), plain));

// Đủ mọi từ, mỗi từ ở bất kỳ phần nào (tên, thẻ, từng đoạn); một cụm thì phải liền nhau trong một phần.
export const hasEveryTerm = ({ terms }: TermSearch, keys: readonly string[]) =>
  terms.length > 0 &&
  terms.every((term) => keys.some((text) => text.includes(term)));

/** Số từ khác nhau của ô tìm có trong `text`. */
export function matchedTerms(search: TermSearch, text: string): number {
  const [part] = searchKeys([text], search.plain);
  return search.terms.filter((term) => part.includes(term)).length;
}

/** Các vùng khớp trên chữ gốc, theo UTF-16 [đầu, cuối). Vùng chồng nhau, hay chỉ cách khoảng trắng, nhập làm một. */
export function termRanges(
  text: string,
  { plain, terms }: TermSearch,
): [number, number][] {
  const list = Array.from(text.matchAll(WORDS), ({ 0: word, index }) => ({
    key: key([word], plain).trim(),
    start: index,
    end: index + word.length,
  }));
  const phrases = terms.map((term) => term.trim().split(" "));
  const ranges: [number, number][] = [];
  for (const [at, { start }] of list.entries())
    for (const phrase of phrases) {
      const place = list.slice(at, at + phrase.length);
      if (place.length < phrase.length) continue;
      if (place.some((word, offset) => word.key !== phrase[offset])) continue;
      const { end } = place[place.length - 1];
      const last = ranges.at(-1);
      if (last && !text.slice(last[1], start).trim())
        last[1] = Math.max(last[1], end);
      else ranges.push([start, end]);
    }
  return ranges;
}
