// Tìm hồ sơ trên cầu mẫu, cùng luật với `profile_search.rs` ở lõi (phiếu P-K19). Hồ sơ mẫu không có bài của
// mục và chữ mẫu đều ngắn nên không cắt mẩu. Hai bên chạy chung ca ở `app/tests/fixtures/p-k19/`.
import { foldVi } from "../text/fold-vi";
import {
  hasEveryTerm,
  matchedTerms,
  parseSearch,
  searchKeys,
  termRanges,
  type TermSearch,
} from "../text/search-terms";
import type { WikiMatchPlace } from "../types/gen/WikiMatchPlace";
import type { WikiProfileGetRes } from "../types/gen/WikiProfileGetRes";
import type { WikiProfileListItem } from "../types/gen/WikiProfileListItem";
import type { WikiProfileMatch } from "../types/gen/WikiProfileMatch";
import type { WikiProfileSearchReq } from "../types/gen/WikiProfileSearchReq";
import type { WikiProfileSearchRes } from "../types/gen/WikiProfileSearchRes";

// Phần của hồ sơ mà lượt tìm đọc; màn Tìm kiếm mẫu chỉ có chừng này.
export type SearchedProfile = Pick<
  WikiProfileGetRes,
  "id" | "title" | "summary" | "other_names" | "sections"
>;

interface Part {
  place: WikiMatchPlace;
  label: string | null;
  hidden: boolean;
  text: string;
}

const nameParts = (profile: SearchedProfile): Part[] =>
  [profile.title, ...profile.other_names.map(({ text }) => text)].map(
    (text, at) => ({
      place: at === 0 ? "title" : "alias",
      label: null,
      hidden: false,
      text,
    }),
  );

function contentParts({ summary, sections }: SearchedProfile): Part[] {
  const hidden = new Set(
    sections.filter((section) => section.hidden).map(({ code }) => code),
  );
  const fields = sections.flatMap((section) =>
    section.fields.flatMap((field): Part[] =>
      field.value?.kind === "text" && !field.hidden
        ? [
            {
              place: "field",
              label: field.name,
              hidden:
                section.hidden ||
                (section.parent_code !== null &&
                  hidden.has(section.parent_code)),
              text: field.value.text,
            },
          ]
        : [],
    ),
  );
  return summary?.trim()
    ? [
        { place: "summary", label: null, hidden: false, text: summary },
        ...fields,
      ]
    : fields;
}

// Phần có nhiều từ nhất, phần đang hiện trước phần ẩn, bằng nhau thì phần đứng trước.
function best(parts: readonly Part[], search: TermSearch): Part | undefined {
  const score = (part: Part) =>
    matchedTerms(search, part.text) * 2 - Number(part.hidden);
  return parts.reduce<Part | undefined>((top, part) => {
    if (matchedTerms(search, part.text) === 0) return top;
    return top && score(top) >= score(part) ? top : part;
  }, undefined);
}

function matchOf(
  profile: SearchedProfile,
  search: TermSearch,
): WikiProfileMatch | null {
  const names = nameParts(profile);
  const content = contentParts(profile);
  const keysOf = (parts: readonly Part[]) =>
    searchKeys(
      parts.map(({ text }) => text),
      search.plain,
    );
  if (!hasEveryTerm(search, keysOf([...names, ...content]))) return null;
  const part = hasEveryTerm(search, keysOf(names))
    ? best(names, search)
    : (best(content, search) ?? best(names, search));
  if (!part) return null;
  return {
    profile_id: profile.id,
    place: part.place,
    label: part.label,
    section_hidden: part.hidden,
    excerpt: part.text,
    matches_utf16: termRanges(part.text, search),
  };
}

const isName = ({ place }: WikiProfileMatch) =>
  place === "title" || place === "alias";

/** `profiles` là các hồ sơ đang dùng trong phạm vi và loại của yêu cầu. */
export function searchProfiles<P extends SearchedProfile>(
  profiles: readonly P[],
  { text, limit, with_profiles }: WikiProfileSearchReq,
  itemOf: (profile: P) => WikiProfileListItem,
): WikiProfileSearchRes {
  const search = parseSearch(text);
  const found = profiles
    .flatMap((profile) => {
      const match = matchOf(profile, search);
      return match ? [{ profile, match, key: foldVi(profile.title) }] : [];
    })
    .sort(
      (a, b) =>
        Number(isName(b.match)) - Number(isName(a.match)) ||
        (a.key < b.key ? -1 : a.key > b.key ? 1 : 0),
    );
  return {
    matches: found
      .slice(0, limit)
      .map(({ profile, match }) =>
        with_profiles ? { ...match, profile: itemOf(profile) } : match,
      ),
    total: found.length,
    index_updating: false,
  };
}
