// Dữ liệu mẫu của danh sách và trang hồ sơ (phiếu P-B65), dựng từ `SAMPLE_WORKSPACE`. Các kiểu ở đây là phần
// kiểu sinh từ lõi chưa có; phiếu nối lệnh thay bằng kiểu sinh.
import { SAMPLE_WORKSPACE } from "../../samples/workspace";
import type { WikiProfileListItem } from "../../types/gen/WikiProfileListItem";

export interface WikiTypeEntry {
  type_code: string;
  name: string;
  hidden: boolean;
}

export interface WikiSectionEntry {
  section_code: string;
  name: string;
  // `["*"]` hoặc danh sách `type_code`, như `wiki_section_catalog.applies_to`.
  applies_to: readonly string[];
}

export interface WikiOtherName {
  text: string;
  // Tên của hồ sơ đã gộp vào hồ sơ này.
  merged: boolean;
}

export type WikiSource = { kind: "shared" } | { kind: "story"; title: string };

export interface WikiProfileRow extends WikiProfileListItem {
  summary: string;
  updated_utc_ms: number;
  source: WikiSource;
  other_names: readonly WikiOtherName[];
}

export interface WikiQuote {
  profile_title: string;
  section_name: string;
  text: string;
}

export interface WikiSectionContent {
  section_code: string;
  text?: string;
  fields?: readonly { name: string; value: string }[];
  quote?: WikiQuote;
}

export type WikiProfileResult =
  | { kind: "profile"; row: WikiProfileRow; contents: WikiSectionContent[] }
  | { kind: "merged"; title: string; into: { id: string; title: string } }
  | { kind: "not_found" };

const CUSTOM_TYPE = "natural_phenomenon";

// `[wiki_type]` của danh_muc_ma.toml và một loại tác giả tự đặt.
export const SAMPLE_TYPES: readonly WikiTypeEntry[] = [
  { type_code: "character", name: "Nhân vật", hidden: false },
  { type_code: "creature", name: "Sinh vật", hidden: false },
  { type_code: "item", name: "Vật phẩm", hidden: false },
  { type_code: "place", name: "Địa điểm", hidden: false },
  { type_code: "organization", name: "Tổ chức", hidden: false },
  { type_code: "term", name: "Thuật ngữ", hidden: false },
  { type_code: "system", name: "Hệ thống, quy tắc", hidden: false },
  { type_code: CUSTOM_TYPE, name: "Hiện tượng thiên nhiên", hidden: false },
];

const section = (
  section_code: string,
  name: string,
  ...applies_to: string[]
): WikiSectionEntry => ({ section_code, name, applies_to });

// `[wiki_section]` của danh_muc_ma.toml. Vắng `knowledge` vì `moc.know` đang tắt.
export const SAMPLE_SECTIONS: readonly WikiSectionEntry[] = [
  section("overview", "Tổng quan", "*"),
  section("relations", "Quan hệ", "*"),
  section("trail", "Hành trình và dấu vết", "*"),
  section("sources", "Nguồn và ghi chú", "*"),
  section(
    "status",
    "Tình trạng",
    "character",
    "creature",
    "item",
    "place",
    "organization",
  ),
  section("abilities", "Chỉ số và năng lực", "character", "creature"),
  section("personality", "Tính cách và động cơ", "character"),
  section("habitat", "Tập tính và môi trường", "creature"),
  section("properties", "Đặc tính và công dụng", "item"),
  section("owners", "Chủ sở hữu", "item"),
  section("geography", "Vị trí và địa lý", "place"),
  section("governance", "Dân cư và cai quản", "place"),
  section("structure", "Cơ cấu và chức vụ", "organization"),
  section("goals_rules", "Mục tiêu và quy tắc", "organization"),
  section("definition", "Định nghĩa và cách dùng", "term"),
  section("system_rules", "Quy tắc và giới hạn", "system"),
  section("ranks", "Thang bậc", "system"),
];

const HANH = "00000000-0000-0000-0000-000000000021";
const SAU = "00000000-0000-0000-0000-000000000022";
const WHARF = "00000000-0000-0000-0000-000000000023";
const LAMP = "6555a091-c9f6-5541-bbf7-19b165bbb147";
const WIND = "0aa470f1-f6a1-5f1f-8322-45648a8a91c5";

const EXTRA_TYPES = new Map([[WIND, [CUSTOM_TYPE]]]);

const CONTENTS = new Map<string, WikiSectionContent[]>([
  [
    HANH,
    [
      {
        section_code: "personality",
        fields: [{ name: "Mong muốn", value: "Đọc được lá thư cha để lại." }],
      },
    ],
  ],
  [
    SAU,
    [
      {
        section_code: "personality",
        fields: [
          { name: "Tính cách", value: "Ít nói, đã hẹn thì giữ lời." },
          { name: "Giọng nói", value: "Chậm, hay bỏ lửng cuối câu." },
        ],
        quote: {
          profile_title: "Bến Gió",
          section_name: "Vị trí và địa lý",
          text: "Chuyến cuối rời bến khi triều vừa đứng.",
        },
      },
      {
        section_code: "sources",
        fields: [
          { name: "Căn cứ", value: "Chương 12 · Cầu Bến Gió" },
          { name: "Ghi chú", value: "Giữ kín việc ông từng quen cha Hạnh." },
        ],
      },
    ],
  ],
  [
    WHARF,
    [
      {
        section_code: "status",
        fields: [{ name: "Tình trạng", value: "Còn đò chạy mỗi ngày" }],
      },
      {
        section_code: "geography",
        fields: [{ name: "Vị trí", value: "Cạnh cửa sông, dưới chân cầu" }],
      },
    ],
  ],
  [
    LAMP,
    [
      {
        section_code: "properties",
        text: "Soi đường cho đò cập bến lúc trời tối.",
      },
      {
        section_code: "owners",
        fields: [{ name: "Chủ sở hữu", value: "Ông Sáu" }],
      },
    ],
  ],
  [
    WIND,
    [
      {
        section_code: "definition",
        text: "Gió thổi từ biển vào, thường mạnh lên khi nước lớn.",
      },
    ],
  ],
]);

const MERGED_INTO = new Map(
  SAMPLE_WORKSPACE.wiki_redirects.map(({ from_profile_id, to_profile_id }) => [
    from_profile_id,
    to_profile_id,
  ]),
);

function sourceOf(profileId: string): WikiSource {
  const scope = SAMPLE_WORKSPACE.objects.find(
    ({ object_id }) => object_id === profileId,
  )?.owner_scope_id;
  const story = SAMPLE_WORKSPACE.stories.find(
    ({ story_id }) => story_id === scope,
  );
  return story ? { kind: "story", title: story.title } : { kind: "shared" };
}

function aliasesOf(profileId: string): string[] {
  return SAMPLE_WORKSPACE.wiki_names
    .filter(({ profile_id }) => profile_id === profileId)
    .map(({ name_text }) => name_text);
}

function otherNames(profileId: string): WikiOtherName[] {
  const merged = SAMPLE_WORKSPACE.wiki_profiles.filter(
    ({ profile_id }) => MERGED_INTO.get(profile_id) === profileId,
  );
  return [
    ...aliasesOf(profileId).map((text) => ({ text, merged: false })),
    ...merged
      .flatMap(({ profile_id, title }) => [title, ...aliasesOf(profile_id)])
      .map((text) => ({ text, merged: true })),
  ];
}

export const SAMPLE_ROWS: readonly WikiProfileRow[] =
  SAMPLE_WORKSPACE.wiki_profiles
    .filter(({ profile_id }) => !MERGED_INTO.has(profile_id))
    .map(({ profile_id: id, title, summary, updated_utc_ms }) => ({
      id,
      title,
      summary,
      updated_utc_ms,
      types: [
        ...SAMPLE_WORKSPACE.wiki_profile_types
          .filter(({ profile_id }) => profile_id === id)
          .map(({ type_code }) => type_code),
        ...(EXTRA_TYPES.get(id) ?? []),
      ],
      source: sourceOf(id),
      other_names: otherNames(id),
    }));

const MANY = 300;

// Tình huống `many`: hồ sơ của bộ mẫu và hồ sơ đánh số cho đủ 300.
export const SAMPLE_MANY_ROWS: readonly WikiProfileRow[] = [
  ...SAMPLE_ROWS,
  ...Array.from({ length: MANY - SAMPLE_ROWS.length }, (_, index) => {
    const model = SAMPLE_ROWS[index % SAMPLE_ROWS.length];
    const number = String(index + 1).padStart(3, "0");
    return {
      ...model,
      id: `sample-${number}`,
      title: `Hồ sơ mẫu ${number}`,
      other_names: [],
    };
  }),
];

export function sampleProfile(id: string | null): WikiProfileResult {
  const into = SAMPLE_ROWS.find((row) => row.id === MERGED_INTO.get(id ?? ""));
  if (into) {
    const title =
      SAMPLE_WORKSPACE.wiki_profiles.find(({ profile_id }) => profile_id === id)
        ?.title ?? "";
    return { kind: "merged", title, into: { id: into.id, title: into.title } };
  }
  const row = SAMPLE_MANY_ROWS.find((candidate) => candidate.id === id);
  return row
    ? { kind: "profile", row, contents: CONTENTS.get(row.id) ?? [] }
    : { kind: "not_found" };
}
