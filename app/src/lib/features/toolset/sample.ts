// Bộ công cụ mẫu (phiếu P-B84). Bốn bảng đầu chép từ `docs/phat-trien/sqlite/danh_muc_ma.toml`; bộ thử Node so lại với
// tệp đó. Phiếu nối lệnh thay cả tệp này.
import {
  SAMPLE_SCOPE_SHARED_REFS,
  SAMPLE_WORKSPACE,
} from "../../samples/workspace";
import type { VolumeOption } from "./labels";
import type { Catalog, Level, ToolsetSettings } from "./toolset";

// `[feature]`, chỉ phần của mười mô-đun: tính năng của phần nền luôn bật nên không có hàng.
const FEATURES: readonly (readonly [string, string, Level, string])[] = [
  ["idea.quick", "m01_idea", "basic", "Ghi nhanh, gắn thẻ"],
  ["idea.review", "m01_idea", "adv", "Duyệt nhanh, vòng đời"],
  [
    "wiki.prof",
    "m02_wiki",
    "basic",
    "Hồ sơ, mục chọn theo nhãn, hồ sơ Dùng chung",
  ],
  ["wiki.cite", "m02_wiki", "basic", "Nguồn tư liệu, trích dẫn"],
  ["wiki.canon", "m02_wiki", "adv", "Canon nguồn"],
  ["wiki.rel", "m03_rel", "basic", "Quan hệ trực tiếp, gia phả"],
  ["wiki.relx", "m03_rel", "adv", "Quan hệ nâng cao"],
  ["wiki.place", "m03_rel", "adv", "Nơi chốn: cai quản, đường đi"],
  ["wiki.stat", "m03_rel", "basic", "Hệ cấp bậc, cây kỹ năng, chỉ số"],
  ["tl.lin", "m04_tl", "basic", "Cảnh theo Chương, Arc"],
  ["tl.multi", "m04_tl", "adv", "Làn góc nhìn, đa tuyến"],
  ["tl.series", "m04_tl", "adv", "Xuyên Quyển, phân bổ"],
  ["search.scene", "m04_tl", "adv", "Tìm cảnh"],
  ["tl.world", "m05_cal", "basic", "Thời gian thế giới, hồi tưởng"],
  ["tl.cal", "m05_cal", "basic", "Lịch hư cấu"],
  ["tl.calx", "m05_cal", "adv", "Nhiều lịch, sự kiện lặp"],
  ["tl.warp", "m05_cal", "adv", "Thời gian đặc biệt"],
  ["wiki.prop", "m06_prop", "basic", "Mệnh đề, lượt, đáp án"],
  ["wiki.time", "m07_moc", "basic", "Hồ sơ tại Chương N"],
  ["moc.know", "m07_moc", "adv", "Ai biết, ai tin sai"],
  ["tl.clue", "m07_moc", "adv", "Manh mối và trình tự tiết lộ"],
  ["search.state", "m07_moc", "adv", "Tìm trạng thái theo mốc"],
  ["jour.goal", "m08_journey", "basic", "Mục tiêu, phiên viết"],
  ["lib.pub", "m09_pub", "basic", "Tiến độ và lần đăng"],
  ["jour.sched", "m09_pub", "adv", "Lịch đăng"],
  ["lang.pair", "m10_tr", "basic", "Bản dịch song song"],
  ["lang.term", "m10_tr", "adv", "Thuật ngữ, tên đa ngôn ngữ"],
];

// `[mo_dun_can]`.
const REQUIRES: Readonly<Record<string, readonly string[]>> = {
  m03_rel: ["m02_wiki"],
  m05_cal: ["m04_tl"],
  m06_prop: ["m02_wiki"],
  m07_moc: ["m02_wiki", "m04_tl"],
};

// Thứ tự hàng theo A22 mục 1.
const MODULE_IDS = [
  "m01_idea",
  "m02_wiki",
  "m03_rel",
  "m06_prop",
  "m04_tl",
  "m05_cal",
  "m07_moc",
  "m08_journey",
  "m09_pub",
  "m10_tr",
];

export const CATALOG: Catalog = {
  modules: MODULE_IDS.map((id) => ({
    id,
    requires: REQUIRES[id] ?? [],
    features: FEATURES.filter(([, owner]) => owner === id).map(
      ([key, , level, name]) => ({ key, level, name }),
    ),
  })),
  // `[kit_base]`.
  bases: [
    { key: "free", name: "Viết tự do", features: ["idea.quick"] },
    {
      key: "mix",
      name: "Kết hợp",
      features: ["idea.quick", "wiki.prof", "wiki.rel", "tl.lin"],
    },
    {
      key: "plan",
      name: "Lập kế hoạch",
      features: [
        "idea.quick",
        "idea.review",
        "wiki.prof",
        "wiki.time",
        "wiki.rel",
        "wiki.relx",
        "tl.lin",
        "tl.world",
        "tl.multi",
        "tl.cal",
      ],
    },
    { key: "none", name: "Tự chọn từ đầu", features: [] },
  ],
  // `[kit_pack_group]`.
  packGroups: [
    { key: "genre", name: "Thể loại" },
    { key: "form", name: "Cấu trúc, quy mô" },
    { key: "pub", name: "Phát hành, ngôn ngữ" },
  ],
  // `[kit_pack]`.
  packs: [
    {
      key: "fan",
      group: "genre",
      name: "Huyền huyễn, Fantasy, Khoa học viễn tưởng",
      features: [
        "wiki.prof",
        "wiki.time",
        "wiki.rel",
        "wiki.place",
        "tl.lin",
        "tl.world",
        "tl.cal",
        "search.state",
      ],
    },
    {
      key: "tien",
      group: "genre",
      name: "Tiên hiệp, Tu chân, Võ hiệp",
      features: [
        "wiki.prof",
        "wiki.time",
        "wiki.stat",
        "wiki.rel",
        "wiki.relx",
        "tl.lin",
        "tl.world",
        "tl.warp",
        "search.state",
      ],
    },
    {
      key: "mys",
      group: "genre",
      name: "Trinh thám, Bí ẩn, Kinh dị",
      features: [
        "wiki.prof",
        "wiki.prop",
        "wiki.time",
        "moc.know",
        "wiki.relx",
        "tl.lin",
        "tl.world",
        "tl.clue",
        "search.scene",
      ],
    },
    {
      key: "rom",
      group: "genre",
      name: "Ngôn tình, Tình cảm",
      features: ["wiki.prof", "wiki.time", "wiki.rel", "moc.know", "tl.lin"],
    },
    {
      key: "rpg",
      group: "genre",
      name: "LitRPG, Hệ thống, Game",
      features: [
        "wiki.prof",
        "wiki.time",
        "wiki.stat",
        "wiki.rel",
        "wiki.relx",
        "tl.lin",
        "search.state",
      ],
    },
    {
      key: "his",
      group: "genre",
      name: "Lịch sử, Dã sử",
      features: [
        "wiki.prof",
        "wiki.cite",
        "wiki.rel",
        "tl.lin",
        "tl.world",
        "tl.cal",
        "tl.calx",
      ],
    },
    {
      key: "fanf",
      group: "genre",
      name: "Đồng nhân, Fanfiction",
      features: ["wiki.prof", "wiki.canon", "tl.lin", "tl.world"],
    },
    {
      key: "life",
      group: "genre",
      name: "Đời thường, Hiện đại, Học đường",
      features: ["wiki.prof", "jour.goal"],
    },
    {
      key: "pov",
      group: "form",
      name: "Đa tuyến, Đa góc nhìn, Phi tuyến",
      features: ["tl.lin", "tl.world", "tl.multi", "ed.multi", "search.scene"],
    },
    {
      key: "series",
      group: "form",
      name: "Series nhiều Quyển",
      features: ["wiki.prof", "wiki.canon", "tl.lin", "tl.series"],
    },
    { key: "short", group: "form", name: "Truyện ngắn, Tản văn", features: [] },
    {
      key: "serial",
      group: "pub",
      name: "Đăng kỳ, Web novel",
      features: ["lib.pub", "jour.goal", "jour.sched"],
    },
    {
      key: "trans",
      group: "pub",
      name: "Dịch, Song ngữ",
      features: ["lang.pair", "lang.term", "wiki.prof"],
    },
  ],
};

const story = SAMPLE_WORKSPACE.stories[0];
export const SAMPLE_STORY_TITLE = story?.title ?? "";
export const SAMPLE_VOLUMES: readonly VolumeOption[] = SAMPLE_WORKSPACE.volumes
  .filter(({ story_id }) => story_id === story?.story_id)
  .map(({ volume_id, title }) => ({ id: volume_id, title }));

// Đếm như danh sách Wiki (P-B65): hồ sơ đang dùng của Truyện và hồ sơ Dùng chung Truyện tham chiếu, bỏ hồ sơ đã gộp.
export const SAMPLE_WIKI_PROFILES = SAMPLE_WORKSPACE.wiki_profiles.filter(
  ({ profile_id }) => {
    const object = SAMPLE_WORKSPACE.objects.find(
      ({ object_id }) => object_id === profile_id,
    );
    const merged = SAMPLE_WORKSPACE.wiki_redirects.some(
      ({ from_profile_id }) => from_profile_id === profile_id,
    );
    const used =
      object?.owner_scope_id === story?.story_id ||
      SAMPLE_SCOPE_SHARED_REFS.some(
        ({ using_scope_id, object_id }) =>
          using_scope_id === story?.story_id && object_id === profile_id,
      );
    return object?.lifecycle === "active" && !merged && used;
  },
).length;

export const SAMPLE_SETTINGS: ToolsetSettings = {
  story: { base: "free", packs: [], own: {} },
  volumes: {},
  // A10: Truyện mới bắt đầu bằng cách viết Kết hợp.
  newStory: { base: "mix", packs: [], own: {} },
};

// `?case=stale`: nơi khác vừa bật Hành trình viết ở Truyện này trong lúc hộp xem trước đang mở.
export const withOutsideChange = (
  settings: ToolsetSettings,
): ToolsetSettings => ({
  ...settings,
  story: {
    ...settings.story,
    own: { ...settings.story.own, m08_journey: ["jour.goal"] },
  },
});
