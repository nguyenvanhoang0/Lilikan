// Danh mục của trang «Thư viện chức năng» (phiếu P-F70, ca 11; F9 mục 1). Nhóm, tên và công tắc của mô-đun lấy từ danh
// mục của Bộ công cụ; ở đây chỉ ghi nơi mở. Chức năng chưa có màn thật thì không ghi. Bộ thử Node đỏ khi sổ đăng ký có
// màn thật mà danh mục này chưa nhắc tới.
import { foldVi } from "../../text/fold-vi";
import { CATALOG } from "../toolset/catalog";

export type FeatureOpening =
  | { readonly kind: "library" }
  | { readonly kind: "search" }
  // Về nơi đang viết, chưa viết gì thì về Thư viện.
  | { readonly kind: "writing" }
  | { readonly kind: "settings"; readonly group: "keys" | "data" }
  // Màn đã đăng ký; `story`: mở với Truyện đang chọn ở đầu trang.
  | { readonly kind: "view"; readonly id: string; readonly story?: true }
  // Tab của trang Truyện đang chọn.
  | { readonly kind: "tab"; readonly id: string };

export interface FeatureEntry {
  readonly id: string;
  // `core`: luôn có; còn lại là mã mô-đun của Bộ công cụ.
  readonly group: string;
  readonly nameKey: string;
  readonly opening: FeatureOpening;
  // Mã công tắc; chức năng luôn có thì không có.
  readonly feature?: string;
  // Lõi xét công tắc ở Thư viện chứ không ở Truyện, như `featureScope` của sổ đăng ký.
  readonly scope?: "library";
}

const CORE_GROUP = "core";

const CORE: readonly Omit<FeatureEntry, "group">[] = [
  {
    id: "library",
    nameKey: "shell.nav.library",
    opening: { kind: "library" },
  },
  {
    id: "writing",
    nameKey: "settings_general.group.write",
    opening: { kind: "writing" },
  },
  { id: "search", nameKey: "shell.nav.search", opening: { kind: "search" } },
  {
    id: "versions",
    nameKey: "versions.panel.title",
    opening: { kind: "writing" },
  },
  {
    id: "checks",
    nameKey: "writing_checks.title",
    opening: { kind: "writing" },
  },
  {
    id: "palette",
    nameKey: "command_palette.title.commands",
    opening: { kind: "writing" },
  },
  {
    id: "review",
    nameKey: "review_queue.title",
    opening: { kind: "tab", id: "review-queue" },
  },
  {
    id: "archive",
    nameKey: "archive.title",
    opening: { kind: "view", id: "archive" },
  },
  {
    id: "export",
    nameKey: "transfer.export.title",
    opening: { kind: "view", id: "export-markdown" },
  },
  {
    id: "backup",
    nameKey: "settings.backup.tab",
    opening: { kind: "settings", group: "data" },
  },
  {
    id: "toolset",
    nameKey: "toolset.page.title",
    opening: { kind: "view", id: "toolset", story: true },
  },
  {
    id: "keys",
    nameKey: "settings_general.group.keys",
    opening: { kind: "settings", group: "keys" },
  },
];

// Nơi mở của từng công tắc đã có màn thật.
const OPENINGS: Readonly<
  Record<string, Pick<FeatureEntry, "id" | "opening" | "scope">>
> = {
  "idea.quick": { id: "ideas", opening: { kind: "view", id: "ideas" } },
  "idea.review": { id: "idea_review", opening: { kind: "view", id: "ideas" } },
  "wiki.prof": { id: "wiki", opening: { kind: "view", id: "wiki" } },
  "tl.lin": { id: "timeline", opening: { kind: "view", id: "timelines" } },
  "jour.goal": {
    id: "journey",
    opening: { kind: "view", id: "journey", story: true },
    scope: "library",
  },
  "lib.pub": { id: "progress", opening: { kind: "tab", id: "progress" } },
  "lang.term": {
    id: "terms",
    opening: { kind: "view", id: "translation-terms", story: true },
  },
};

export const FEATURE_ENTRIES: readonly FeatureEntry[] = [
  ...CORE.map((entry) => ({ ...entry, group: CORE_GROUP })),
  ...CATALOG.modules.flatMap(({ id: group, features }) =>
    features.flatMap(({ key }) =>
      Object.hasOwn(OPENINGS, key)
        ? [
            {
              ...OPENINGS[key],
              group,
              nameKey: `toolset.feature.${key}`,
              feature: key,
            },
          ]
        : [],
    ),
  ),
];

export const needsStory = ({ opening }: FeatureEntry): boolean =>
  opening.kind === "tab" || (opening.kind === "view" && opening.story === true);

export const groupKey = (group: string): string =>
  group === CORE_GROUP
    ? "settings_general.features.always"
    : `toolset.module.${group}`;

export interface FeatureGroup {
  readonly id: string;
  readonly entries: readonly FeatureEntry[];
}

// Tìm không phân biệt dấu trên tên, tên nhóm, câu giải thích và nơi mở.
export function findFeatures(
  query: string,
  label: (key: string) => string,
): readonly FeatureGroup[] {
  const needle = foldVi(query.trim().replace(/\s+/gu, " "));
  const found = FEATURE_ENTRIES.filter(({ id, group, nameKey }) =>
    foldVi(
      [
        nameKey,
        groupKey(group),
        `settings_general.features.${id}`,
        `settings_general.features.${id}.place`,
      ]
        .map(label)
        .join(" "),
    ).includes(needle),
  );
  return [...new Set(found.map(({ group }) => group))].map((id) => ({
    id,
    entries: found.filter(({ group }) => group === id),
  }));
}
