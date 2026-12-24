// Dữ liệu mẫu của Cài đặt soạn thảo (phiếu P-B78): ba danh sách theo bản thử A22 và ba Truyện của bộ mẫu chung,
// hai Tham chiếu, một Bản riêng. Hồ sơ và cảnh chưa đủ trong bộ mẫu thì thêm ID ở đây.
import { SAMPLE_WORKSPACE } from "../../samples/workspace";
import {
  EMPTY_LISTS,
  type ColorCode,
  type ListItem,
  type ListsData,
  type StoryLists,
} from "./lists";

const MANY_TAGS = 200;

function item(id: string, name: string, color: ColorCode): ListItem {
  return { id, name, color, hidden: false };
}

function padded(known: readonly string[], prefix: string, count: number) {
  return Array.from(
    { length: count },
    (_, index) => known[index] ?? `${prefix}-${index + 1}`,
  );
}

const profiles = padded(
  SAMPLE_WORKSPACE.wiki_profiles.map((profile) => profile.profile_id),
  "profile",
  20,
);
const scenes = padded(
  SAMPLE_WORKSPACE.tl_scenes.map((scene) => scene.scene_id),
  "scene",
  24,
);

const [first, second, third] = SAMPLE_WORKSPACE.stories;

export const DEFAULT_STORY_ID = first?.story_id ?? "";

const FOLLOWERS: readonly StoryLists[] = [
  {
    story_id: DEFAULT_STORY_ID,
    title: first?.title ?? "",
    mode: "reference",
    items: EMPTY_LISTS,
    uses: {
      "tag-minor": profiles.slice(0, 7),
      // Hồ sơ thứ bảy mang cả hai thẻ, để thấy gộp không đếm hai lần.
      "tag-wharf": profiles.slice(6, 9),
      "kind-character": profiles.slice(0, 6),
      "kind-place": profiles.slice(6, 9),
      "scene-dialogue": scenes.slice(0, 12),
      "scene-transition": scenes.slice(12, 18),
    },
  },
  {
    story_id: second?.story_id ?? "",
    title: second?.title ?? "",
    mode: "reference",
    items: EMPTY_LISTS,
    uses: {
      "tag-minor": profiles.slice(9, 14),
      "kind-character": profiles.slice(9, 12),
      "kind-place": profiles.slice(12, 14),
      "scene-dialogue": scenes.slice(18, 24),
    },
  },
];

const OWN: StoryLists = {
  story_id: third?.story_id ?? "",
  title: third?.title ?? "",
  mode: "own",
  items: {
    tag: [
      item("own-minor", "Nhân vật phụ", "green"),
      item("own-wharf", "Bến sông", "blue"),
      item("own-ferry", "Đò ngang", "ochre"),
      item("own-hamlet", "Xóm chài", "default"),
    ],
    kind: [item("own-character", "Nhân vật", "default")],
    scene: [item("own-dialogue", "Hội thoại", "ochre")],
  },
  uses: {
    "own-minor": profiles.slice(14, 17),
    "own-ferry": profiles.slice(16, 18),
    "own-character": profiles.slice(14, 18),
  },
};

export const SAMPLE_LISTS: ListsData = {
  library: {
    tag: [
      item("tag-minor", "Nhân vật phụ", "green"),
      item("tag-wharf", "Bến sông", "blue"),
      item("tag-riverside", "Địa danh ven sông", "blue"),
    ],
    kind: [
      item("kind-character", "Nhân vật", "default"),
      item("kind-place", "Địa điểm", "default"),
      item("kind-spot", "Nơi chốn", "default"),
    ],
    scene: [
      item("scene-dialogue", "Hội thoại", "ochre"),
      item("scene-transition", "Chuyển cảnh", "blue"),
      item("scene-flashback", "Hồi tưởng", "ochre"),
    ],
  },
  stories: [...FOLLOWERS, OWN],
};

export const SAMPLE_FIRST: ListsData = {
  ...SAMPLE_LISTS,
  library: { ...SAMPLE_LISTS.library, tag: [] },
};

export const SAMPLE_MANY: ListsData = {
  ...SAMPLE_LISTS,
  library: {
    ...SAMPLE_LISTS.library,
    tag: [
      ...SAMPLE_LISTS.library.tag,
      ...Array.from(
        { length: MANY_TAGS - SAMPLE_LISTS.library.tag.length },
        (_, index) =>
          item(`tag-many-${index + 1}`, `Bến số ${index + 1}`, "default"),
      ),
    ],
  },
};

// Chữ có sẵn trong ô tìm của tình huống «Không khớp».
export const SAMPLE_NO_MATCH_QUERY = "cầu khỉ";
