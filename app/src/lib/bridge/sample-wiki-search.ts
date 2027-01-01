// Tìm hồ sơ trên cầu mẫu, cùng kết quả với `wiki_profile_search` ở lõi (phiếu P-K19). Hai bên chạy chung bộ ca
// ở `app/tests/fixtures/p-k19/profile-search.json`.
import { foldVi } from "../text/fold-vi";
import { hasEveryTerm, parseSearch, searchKeys } from "../text/search-terms";
import type { DocTarget } from "../types/gen/DocTarget";
import type { WikiMatchPlace } from "../types/gen/WikiMatchPlace";
import type { WikiProfileGetRes } from "../types/gen/WikiProfileGetRes";
import type { WikiProfileMatch } from "../types/gen/WikiProfileMatch";
import type { WikiProfileSearchReq } from "../types/gen/WikiProfileSearchReq";
import type { WikiProfileSearchRes } from "../types/gen/WikiProfileSearchRes";
import { phraseRange } from "./search-matches";

export type SearchedProfile = Pick<
  WikiProfileGetRes,
  "id" | "title" | "summary" | "type_codes" | "other_names" | "sections"
>;

interface Passage {
  readonly place: WikiMatchPlace;
  readonly hidden: boolean;
  readonly text: string;
}

const SENTENCES = new Intl.Segmenter("vi", { granularity: "sentence" });

const isName = ({ kind }: WikiMatchPlace) =>
  kind === "title" || kind === "other_name";

// Các từ và cụm của ô tìm như tác giả gõ, để tìm lại chỗ tô.
const termsOf = (query: string) =>
  query
    .split('"')
    .flatMap((part, at, parts) =>
      at % 2 === 1 && at + 1 < parts.length
        ? [part]
        : (part.normalize("NFC").match(/[\p{L}\p{N}\p{M}]+/gu) ?? []),
    );

export function searchProfiles(
  profiles: readonly SearchedProfile[],
  { text, types, limit }: WikiProfileSearchReq,
  bodyText: (target: DocTarget) => readonly string[],
): WikiProfileSearchRes {
  const search = parseSearch(text);
  const mode = search.plain ? "folded" : "accented";

  function passages(profile: SearchedProfile): Passage[] {
    const at = (place: WikiMatchPlace, words: string, hidden = false) => ({
      place,
      hidden,
      text: words,
    });
    const isHidden = (code: string | null): boolean =>
      profile.sections.some((s) => s.code === code && s.hidden);
    return [
      at({ kind: "title" }, profile.title),
      ...profile.other_names.map((name) =>
        at({ kind: "other_name" }, name.text),
      ),
      ...(profile.summary ? [at({ kind: "summary" }, profile.summary)] : []),
      ...profile.sections.flatMap((section) =>
        section.fields.flatMap(({ value, name, code, hidden }) =>
          value?.kind === "text"
            ? [
                at(
                  { kind: "field", name: name ?? code },
                  value.text,
                  hidden || section.hidden || isHidden(section.parent_code),
                ),
              ]
            : [],
        ),
      ),
      ...profile.sections.flatMap((section) =>
        (section.body ? bodyText(section.body) : []).map((words) =>
          at(
            { kind: "body", section: section.name },
            words,
            section.hidden || isHidden(section.parent_code),
          ),
        ),
      ),
    ];
  }

  const read = profiles
    .filter(
      ({ type_codes }) =>
        !types?.length || type_codes.some((code) => types.includes(code)),
    )
    .map((profile) => ({ profile, all: passages(profile) }));
  const has = (term: string, words: string) =>
    phraseRange(words, term, mode) !== null;
  // Tô cả câu gõ khi đoạn có nguyên câu, không thì tô từ hiếm nhất.
  const typed = termsOf(text);
  const terms = typed
    .map((term) => ({
      term,
      count: read.flatMap(({ all }) => all.filter((p) => has(term, p.text)))
        .length,
    }))
    .sort((a, b) => a.count - b.count)
    .map(({ term }) => term);

  const items = read.flatMap(({ profile, all }): WikiProfileMatch[] => {
    const every = (list: readonly Passage[]) =>
      hasEveryTerm(
        search,
        searchKeys(
          list.map((p) => p.text),
          search.plain,
        ),
      );
    if (!every(all)) return [];
    const names = all.filter(({ place }) => isName(place));
    const matchCount = (p: Passage) =>
      terms.filter((term) => has(term, p.text)).length;
    const rest = all
      .filter((p) => !isName(p.place) && matchCount(p) > 0)
      .sort(
        (a, b) =>
          matchCount(b) - matchCount(a) || Number(a.hidden) - Number(b.hidden),
      );
    const marked = terms.find((term) =>
      names.some((name) => has(term, name.text)),
    );
    const found =
      (every(names) ? undefined : rest[0]) ??
      names.find((name) => marked !== undefined && has(marked, name.text));
    const term = found && terms.find((word) => has(word, found.text));
    const range =
      found &&
      (phraseRange(found.text, typed.join(" "), mode) ??
        (term ? phraseRange(found.text, term, mode) : null));
    if (!found || !range) return [];
    const { excerpt, start } = isName(found.place)
      ? { excerpt: found.text, start: 0 }
      : sentenceAt(found.text, range[0]);
    return [
      {
        profile_id: profile.id,
        title: profile.title,
        types: profile.type_codes,
        summary: profile.summary,
        other_names: profile.other_names,
        place: found.place,
        hidden: found.hidden,
        excerpt,
        match_utf16: [range[0] - start, range[1] - start],
      },
    ];
  });
  const key = ({ place, title }: WikiProfileMatch) =>
    `${isName(place) ? 0 : 1}${foldVi(title)}`;
  items.sort((a, b) => (key(a) < key(b) ? -1 : key(a) > key(b) ? 1 : 0));
  return {
    items: items.slice(0, limit),
    total: items.length,
    index_updating: false,
  };
}

function sentenceAt(text: string, at: number) {
  const { segment, index } = SENTENCES.segment(text).containing(at) ?? {
    segment: text,
    index: 0,
  };
  const excerpt = segment.trim();
  return { excerpt, start: index + segment.indexOf(excerpt) };
}
