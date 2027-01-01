// Lọc danh sách và chia nhóm trang hồ sơ (phiếu P-B65); không đọc bộ mẫu.
import { tagKey } from "../../bridge/tag-key";
import { foldVi } from "../../text/fold-vi";
import type { WikiProfileMatch } from "../../types/gen/WikiProfileMatch";
import type {
  WikiOtherName,
  WikiProfileRow,
  WikiSectionEntry,
  WikiTypeEntry,
} from "./sample";

// Giá trị mặc định của `lib.page_size` trong danh_muc_ma.toml.
export const DEFAULT_PAGE_SIZE = 24;

export interface WikiFilter {
  query: string;
  // `type_code`, trống là mọi loại.
  type: string;
  // Trống là mọi nguồn.
  source: "" | WikiProfileRow["source"]["kind"];
  // Khóa `tagKey`, trống là mọi tag.
  tag: string;
}

export interface WikiMatch {
  row: WikiProfileRow;
  // Bí danh và tên đã gộp khớp chữ tìm, để tác giả biết vì sao hàng hiện ra.
  matched: readonly WikiOtherName[];
  // Nơi khớp trong hồ sơ, khi tên không có chữ tìm (phiếu P-K19).
  found?: WikiProfileMatch;
}

export interface MatchGroup {
  key: "names" | "content";
  matches: WikiMatch[];
}

const TITLE_COLLATOR = new Intl.Collator("vi");

export function filterRows(
  rows: readonly WikiProfileRow[],
  { query, type, source, tag }: WikiFilter,
): WikiMatch[] {
  const needle = foldVi(query.trim());
  const keyOf = cachedTagKey();
  const matches: WikiMatch[] = [];
  for (const row of rows) {
    if (type !== "" && !row.types.includes(type)) continue;
    if (source !== "" && row.source.kind !== source) continue;
    if (tag !== "" && !row.tags.some((name) => keyOf(name) === tag)) continue;
    const matched =
      needle === ""
        ? []
        : row.other_names.filter(({ text }) => foldVi(text).includes(needle));
    if (matched.length > 0 || foldVi(row.title).includes(needle))
      matches.push({ row, matched });
  }
  return byTitle(matches);
}

const byTitle = (matches: WikiMatch[]) =>
  matches.sort((a, b) => TITLE_COLLATOR.compare(a.row.title, b.row.title));

/**
 * Hai nhóm của danh sách khi có chữ tìm: khớp tên, lọc ngay tại màn nên ra từ phím đầu; rồi các hồ sơ lõi tìm
 * thấy trong nội dung mà nhóm đầu chưa có. Mỗi nhóm xếp theo tên (phiếu P-K19).
 */
export function matchGroups(
  rows: readonly WikiProfileRow[],
  filter: WikiFilter,
  found: readonly WikiProfileMatch[],
): MatchGroup[] {
  const names = filterRows(rows, filter);
  if (found.length === 0) return [{ key: "names", matches: names }];
  const known = new Set(names.map(({ row }) => row.id));
  const added = new Map(
    found
      .filter(({ profile_id }) => !known.has(profile_id))
      .map((match) => [match.profile_id, match]),
  );
  const rest = filterRows(
    rows.filter(({ id }) => added.has(id)),
    { ...filter, query: "" },
  ).map((match) => ({ ...match, found: added.get(match.row.id) }));
  // Các từ rời nhau vẫn nằm đủ trong tên, ví dụ «Sáu ông».
  const inName = ({ found: match }: WikiMatch) =>
    match?.place === "title" || match?.place === "alias";
  return [
    { key: "names", matches: byTitle([...names, ...rest.filter(inName)]) },
    { key: "content", matches: rest.filter((match) => !inName(match)) },
  ];
}

// Hàng nghìn hồ sơ dùng chung vài chục tag, nên mỗi tên chỉ tính khóa một lần trong một lượt lọc.
function cachedTagKey(): (name: string) => string {
  const keys = new Map<string, string>();
  return (name) => {
    let key = keys.get(name);
    if (key === undefined) keys.set(name, (key = tagKey(name)));
    return key;
  };
}

// Tag của các hồ sơ trong danh sách. Trùng tên ở hai nơi là một mục, hiện cách viết đứng trước.
export function tagOptions(
  rows: readonly WikiProfileRow[],
): { value: string; label: string }[] {
  const names = new Set(rows.flatMap(({ tags }) => tags));
  const options = new Map<string, string>();
  for (const name of [...names].sort(TITLE_COLLATOR.compare)) {
    const key = tagKey(name);
    if (!options.has(key)) options.set(key, name);
  }
  return [...options].map(([value, label]) => ({ value, label }));
}

export function typeOptions(types: readonly WikiTypeEntry[]): WikiTypeEntry[] {
  return types.filter(({ hidden }) => !hidden);
}

// 18 mục lưu trong tám nhóm khi đọc (A23). Mã nhóm là mã mục lưu đầu tiên của nhóm, không đặt mã mới.
const SECTION_GROUPS = [
  ["overview", "definition"],
  ["status", "habitat", "geography"],
  ["abilities", "properties", "system_rules", "ranks"],
  ["personality", "goals_rules"],
  ["relations", "owners", "governance", "structure"],
  ["knowledge"],
  ["trail"],
  ["sources"],
] as const;

export type WikiGroupCode = (typeof SECTION_GROUPS)[number][0];

export interface WikiGroup {
  code: WikiGroupCode | "other";
  sections: WikiSectionEntry[];
}

// Nhóm hợp loại khi có ít nhất một mục lưu áp cho một loại của hồ sơ. Mục của tính năng đang tắt không có trong
// `catalog`, nên nhóm của nó tự vắng.
export function applicableGroups(
  catalog: readonly WikiSectionEntry[],
  types: readonly string[],
): WikiGroup[] {
  const byCode = new Map(catalog.map((s) => [s.section_code, s]));
  function root(section: WikiSectionEntry) {
    const seen = new Set<string>();
    while (section.parent && !seen.has(section.section_code)) {
      seen.add(section.section_code);
      const parent = byCode.get(section.parent);
      if (!parent) return section.parent;
      section = parent;
    }
    return section.section_code;
  }
  const groups: WikiGroup[] = SECTION_GROUPS.map((codes) => ({
    code: codes[0],
    sections: codes.flatMap((code) =>
      catalog.filter(
        (section) =>
          root(section) === code &&
          section.applies_to.some(
            (type) => type === "*" || types.includes(type),
          ),
      ),
    ),
  })).filter(({ sections }) => sections.length > 0);
  const known = new Set<string>(SECTION_GROUPS.flat());
  const other = catalog.filter((s) => !known.has(root(s)));
  if (other.length) groups.push({ code: "other", sections: other });
  return groups;
}
