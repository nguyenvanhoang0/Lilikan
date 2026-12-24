// Dữ liệu mẫu của trang soạn hồ sơ (phiếu P-B66), dựng từ `SAMPLE_WORKSPACE`; phiếu nối lệnh thay nguồn này.
import { SAMPLE_WORKSPACE } from "../../samples/workspace";
import {
  blankProfile,
  paragraph,
  type AttributeSource,
  type WikiAttribute,
  type WikiProfile,
  type WikiSectionEntry,
  type WikiTypeEntry,
} from "./profile";

// `[wiki_type]` của danh_muc_ma.toml; bộ thử so từng dòng với tệp đó.
export const SAMPLE_TYPES: readonly WikiTypeEntry[] = [
  { type_code: "character", name: "Nhân vật" },
  { type_code: "creature", name: "Sinh vật" },
  { type_code: "item", name: "Vật phẩm" },
  { type_code: "place", name: "Địa điểm" },
  { type_code: "organization", name: "Tổ chức" },
  { type_code: "term", name: "Thuật ngữ" },
  { type_code: "system", name: "Hệ thống, quy tắc" },
];

export const RELATIONS_FEATURE = "wiki.rel";

const section = (
  section_code: string,
  name: string,
  applies_to: string,
  feature?: string,
): WikiSectionEntry => ({
  section_code,
  name,
  applies_to: applies_to.split(" "),
  ...(feature ? { feature } : {}),
});

// `[wiki_section]` của danh_muc_ma.toml, đúng thứ tự; bộ thử so với tệp đó.
export const SAMPLE_SECTIONS: readonly WikiSectionEntry[] = [
  section("overview", "Tổng quan", "*"),
  section("relations", "Quan hệ", "*", RELATIONS_FEATURE),
  section("knowledge", "Ai biết gì", "*", "moc.know"),
  section("trail", "Hành trình và dấu vết", "*"),
  section("sources", "Nguồn và ghi chú", "*"),
  section("status", "Tình trạng", "character creature item place organization"),
  section("abilities", "Chỉ số và năng lực", "character creature"),
  section("personality", "Tính cách và động cơ", "character"),
  section("habitat", "Tập tính và môi trường", "creature"),
  section("properties", "Đặc tính và công dụng", "item"),
  section("owners", "Chủ sở hữu", "item"),
  section("geography", "Vị trí và địa lý", "place", "wiki.place"),
  section("governance", "Dân cư và cai quản", "place"),
  section("structure", "Cơ cấu và chức vụ", "organization"),
  section("goals_rules", "Mục tiêu và quy tắc", "organization"),
  section("definition", "Định nghĩa và cách dùng", "term"),
  section("system_rules", "Quy tắc và giới hạn", "system"),
  section("ranks", "Thang bậc", "system", "wiki.stat"),
];

// Mô-đun phụ đang bật ở Truyện mẫu. `moc.know` thuộc mức Nâng cao nên tắt.
export const SAMPLE_FEATURES: readonly string[] = [
  RELATIONS_FEATURE,
  "wiki.place",
  "wiki.stat",
];

export const CITED_IN = "cited_in";

const attribute = (
  section_code: string,
  attribute_id: string,
  name: string,
  source: AttributeSource = "typed",
): WikiAttribute => ({ attribute_id, section_code, name, source });

// Cột Trường ở bảng mục của A15 §1, cộng «Neo đậu» của A23 §3. Tên và bí danh không phải trường của trang này.
export const SAMPLE_ATTRIBUTES: readonly WikiAttribute[] = [
  attribute("overview", "cast_role", "Vai trong dàn"),
  attribute("relations", "related", "Hồ sơ liên quan", "relation"),
  attribute("trail", "first_seen", "Lần đầu", "computed"),
  attribute("trail", "last_seen", "Lần cuối", "computed"),
  attribute("sources", "open_issue", "Vấn đề mở"),
  attribute("sources", CITED_IN, "Được trích ở", "computed"),
  attribute("status", "appearance", "Ngoại hình"),
  attribute("status", "health", "Sức khỏe"),
  attribute("status", "whereabouts", "Đang ở"),
  attribute("status", "mooring", "Neo đậu"),
  attribute("abilities", "occupation", "Nghề"),
  attribute("abilities", "limits", "Giới hạn"),
  attribute("personality", "temperament", "Tính cách"),
  attribute("personality", "voice", "Giọng nói"),
  attribute("personality", "desire", "Ham muốn"),
  attribute("personality", "fear", "Nỗi sợ"),
  attribute("habitat", "habitat", "Môi trường sống"),
  attribute("habitat", "behavior", "Tập tính"),
  attribute("habitat", "diet", "Thức ăn"),
  attribute("properties", "material", "Chất liệu, hình dạng"),
  attribute("properties", "purpose", "Công dụng"),
  attribute("properties", "conditions", "Điều kiện dùng"),
  attribute("owners", "current_owner", "Chủ hiện tại", "relation"),
  attribute("owners", "past_owners", "Các đời chủ", "relation"),
  attribute("geography", "located_in", "Nằm trong"),
  attribute("geography", "borders", "Giáp"),
  attribute("geography", "terrain", "Địa hình, khí hậu"),
  attribute("governance", "residents", "Dân cư"),
  attribute("governance", "governed_by", "Cai quản"),
  attribute("structure", "leader", "Người đứng đầu"),
  attribute("structure", "positions", "Chức vụ"),
  attribute("structure", "seat", "Trụ sở"),
  attribute("goals_rules", "goal", "Mục tiêu"),
  attribute("goals_rules", "internal_rules", "Quy tắc nội bộ"),
  attribute("definition", "meaning", "Định nghĩa"),
  attribute("definition", "example", "Ví dụ trong truyện"),
  attribute("definition", "related_terms", "Từ liên quan"),
  attribute("system_rules", "rule", "Quy tắc"),
  attribute("system_rules", "cost", "Giới hạn, cái giá"),
  attribute("system_rules", "exception", "Ngoại lệ"),
  attribute("ranks", "scale", "Hệ bậc"),
  attribute("ranks", "levels", "Các bậc"),
];

export const SAMPLE_LANGUAGE = "vi";

const SAU = "00000000-0000-0000-0000-000000000022";
export const BOAT = "00000000-0000-0000-0000-0000000b6601";
// Hồ sơ của tình huống `first`: đã có tên, chưa có gì khác. Không nằm trong danh sách.
export const EMPTY_BOAT = "00000000-0000-0000-0000-0000000b6602";

// Hồ sơ đã gộp dẫn tới hồ sơ giữ lại.
export const SAMPLE_REDIRECTS: ReadonlyMap<string, string> = new Map(
  SAMPLE_WORKSPACE.wiki_redirects.map(({ from_profile_id, to_profile_id }) => [
    from_profile_id,
    to_profile_id,
  ]),
);

const ownerOf = (profileId: string) =>
  SAMPLE_WORKSPACE.objects.find(({ object_id }) => object_id === profileId)
    ?.owner_scope_id;

// Truyện mẫu là Truyện của Ông Sáu; hồ sơ Dùng chung ở ngoài miền của phiếu.
const STORY_ID = ownerOf(SAU);

const namesOf = (profileId: string) =>
  SAMPLE_WORKSPACE.wiki_names
    .filter(({ profile_id }) => profile_id === profileId)
    .map(({ name_text }) => name_text);

const mergedNames = (profileId: string) =>
  SAMPLE_WORKSPACE.wiki_profiles
    .filter(({ profile_id }) => SAMPLE_REDIRECTS.get(profile_id) === profileId)
    .flatMap(({ profile_id, title }) => [title, ...namesOf(profile_id)]);

const EXTRA: Readonly<Record<string, Partial<WikiProfile>>> = {
  [SAU]: {
    sections: ["overview", "personality"],
    values: {
      temperament: "Ít nói, đã hẹn thì giữ lời.",
      voice: "Chậm, hay bỏ lửng cuối câu.",
    },
  },
};

const BOAT_TITLE = "Con đò của ông Sáu";

export const SAMPLE_PROFILES: readonly WikiProfile[] = [
  ...SAMPLE_WORKSPACE.wiki_profiles
    .filter(
      ({ profile_id }) =>
        ownerOf(profile_id) === STORY_ID && !SAMPLE_REDIRECTS.has(profile_id),
    )
    .map(({ profile_id: id, title, summary }) => ({
      ...blankProfile(id, title),
      types: SAMPLE_WORKSPACE.wiki_profile_types
        .filter(({ profile_id }) => profile_id === id)
        .map(({ type_code }) => type_code),
      other_names: [...namesOf(id), ...mergedNames(id)],
      sections: ["overview"],
      bodies: { overview: paragraph(summary) },
      ...EXTRA[id],
    })),
  {
    ...blankProfile(BOAT, BOAT_TITLE),
    types: ["item"],
    sections: ["overview", "status", "properties", "owners"],
    bodies: {
      overview: paragraph("Thuyền gỗ dùng để đưa người và hàng qua Bến Gió."),
    },
    values: {
      mooring: "Chân Cầu Bến Gió",
      current_owner: "Ông Sáu · từ Chương 1",
    },
    items: {
      overview: [{ kind: "quote", item_id: "boat-quote", profile_id: SAU }],
      properties: [
        {
          kind: "text",
          item_id: "boat-upstream",
          title: "Chèo đò ngược con nước",
          text: "Chỉ ông Sáu chèo được lúc nước ròng; người khác thì đò quay ngang.",
        },
      ],
    },
  },
];

export const SAMPLE_EMPTY_PROFILE = blankProfile(EMPTY_BOAT, BOAT_TITLE);
