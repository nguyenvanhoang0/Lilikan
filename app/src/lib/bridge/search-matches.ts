// Chỉ dùng cho chỉ mục mẫu. N5 xử lý văn bản thật và trả vùng tô UTF-16.
import { foldVi } from "../text/fold-vi";
import { placeTones } from "../text/tone-placement";
import type { MatchMode } from "./search";

const TOKEN = /[\p{L}\p{N}][\p{L}\p{N}\p{M}]*/gu;

function tokens(text: string, mode: MatchMode) {
  return Array.from(text.matchAll(TOKEN), (match) => ({
    text:
      mode === "folded"
        ? foldVi(match[0])
        : placeTones([...match[0].normalize("NFC")])
            .letters.join("")
            .toLowerCase(),
    start: match.index,
    end: match.index + match[0].length,
  }));
}

export function phraseRange(text: string, query: string, mode: MatchMode) {
  const words = tokens(text, mode);
  const phrase = tokens(query, mode).map((word) => word.text);
  if (phrase.length === 0) return null;

  let first: [number, number] | null = null;
  for (let start = 0; start + phrase.length <= words.length; start += 1) {
    if (!phrase.every((word, offset) => word === words[start + offset].text))
      continue;
    const end = start + phrase.length - 1;
    if (first === null) first = [words[start].start, words[end].end];
    else if (words[start].start < first[1]) first[1] = words[end].end;
    else break;
  }
  return first;
}
