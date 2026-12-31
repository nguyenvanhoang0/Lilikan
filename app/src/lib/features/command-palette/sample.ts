// Dữ liệu mẫu của Bảng lệnh và Mở nhanh (phiếu P-B83), dựng từ `SAMPLE_WORKSPACE`; phần bộ mẫu chung chưa có
// (14 Chương, thẻ hồ sơ, danh sách gần đây) theo bản thử A24 và ghi ngay ở đây.
import { SAMPLE_WORKSPACE } from "../../samples/workspace";
import type { ViewState } from "../../shell/view-state";
import type { ChapterId } from "../../types/gen/ChapterId";
import type { DocId } from "../../types/gen/DocId";
import type { PaletteCommand } from "./commands";
import { labelCommand } from "./labels";
import type {
  ChapterItem,
  DocItem,
  PaletteSource,
  ProfileItem,
  TagItem,
} from "./palette";

const CHAPTER_TITLES = [
  "Mùa nước đổ",
  "Bến cũ",
  "Người lái đò",
  "Đêm không trăng",
  "Hội ghe chài",
  "Lá thư thứ nhất",
  "Phố huyện",
  "Gió trở mùa",
  "Người viết thư",
  "Về lại bến",
  "Lá thư gấp tư",
  "Cầu Bến Gió",
  "Con nước ròng",
  "Ngọn đèn dầu",
];
const RESUME_CHAPTER = 12;
const FIRST_VOLUME_CHAPTERS = 6;

const MANY_CHAPTERS = 500;
const MANY_PROFILES = 300;
const CHAPTERS_PER_VOLUME = 25;

// Tên trong `[wiki_type]` của danh_muc_ma.toml.
const TYPE_NAMES: Readonly<Record<string, string>> = {
  character: "Nhân vật",
  place: "Địa điểm",
  item: "Vật phẩm",
  term: "Thuật ngữ",
};

// Phần của dòng danh sách mà Bảng lệnh không hiện.
const UNUSED_FIELDS = {
  scope_id: SAMPLE_WORKSPACE.stories[0].story_id,
  story_title: SAMPLE_WORKSPACE.stories[0].title,
  summary: null,
  updated_utc_ms: 0,
  shared: false,
  other_names: [],
  tags: [],
};

const TAGS: readonly { name: string; profiles: readonly string[] }[] = [
  { name: "Gia đình", profiles: ["Hạnh"] },
  { name: "Bến sông", profiles: ["Bến Gió", "Ông Sáu", "Gió chướng"] },
  { name: "Nhân vật phụ", profiles: ["Ông Sáu"] },
];

const mainChapter = SAMPLE_WORKSPACE.chapters.find(
  ({ title }) => title === CHAPTER_TITLES[RESUME_CHAPTER - 1],
);

const CONTEXT_ID = SAMPLE_WORKSPACE.docs[0].context_id;

function chapter(number: number, title: string, volume: number): ChapterItem {
  const real = number === RESUME_CHAPTER ? mainChapter : undefined;
  return {
    kind: "chapter",
    context_id: CONTEXT_ID,
    id: real?.chapter_id ?? (`sample-chapter-${number}` as ChapterId),
    doc_id: real?.doc_id ?? (`sample-chapter-doc-${number}` as DocId),
    chapter_no: number,
    title,
    volume_title: `Quyển ${volume}`,
  };
}

function chapters(many: boolean): ChapterItem[] {
  const list = CHAPTER_TITLES.map((title, index) =>
    chapter(index + 1, title, index < FIRST_VOLUME_CHAPTERS ? 1 : 2),
  );
  if (!many) return list;
  for (let number = list.length + 1; number <= MANY_CHAPTERS; number += 1)
    list.push(
      chapter(
        number,
        "Những người trở về qua cây cầu",
        Math.ceil(number / CHAPTERS_PER_VOLUME),
      ),
    );
  return list;
}

// Tài liệu không thuộc Chương nào.
function docs(): DocItem[] {
  return SAMPLE_WORKSPACE.docs
    .filter(({ doc_id }) => doc_id !== mainChapter?.doc_id)
    .map(({ doc_id, title }) => ({
      kind: "doc",
      context_id: CONTEXT_ID,
      id: doc_id,
      title,
    }));
}

function profiles(many: boolean): ProfileItem[] {
  const { wiki_profiles, wiki_profile_types, wiki_redirects } =
    SAMPLE_WORKSPACE;
  const merged = new Set(
    wiki_redirects.map(({ from_profile_id }) => from_profile_id),
  );
  const list = wiki_profiles
    .filter(({ profile_id }) => !merged.has(profile_id))
    .map(({ profile_id, title }): ProfileItem => {
      const types = wiki_profile_types
        .filter((type) => type.profile_id === profile_id)
        .map(({ type_code }) => type_code);
      return {
        kind: "profile",
        id: profile_id,
        title,
        types,
        type_name: TYPE_NAMES[types[0] ?? ""] ?? "",
        ...UNUSED_FIELDS,
      };
    });
  if (!many) return list;
  for (let number = list.length + 1; number <= MANY_PROFILES; number += 1)
    list.push({
      kind: "profile",
      id: `sample-profile-${number}`,
      title: `Người qua cầu ${number}`,
      types: ["character"],
      type_name: TYPE_NAMES.character,
      ...UNUSED_FIELDS,
    });
  return list;
}

function tags(known: readonly ProfileItem[]): TagItem[] {
  const titles = new Set(known.map(({ title }) => title));
  return TAGS.map(({ name, profiles: tagged }) => ({
    kind: "tag",
    id: `sample-tag-${name}`,
    title: name,
    profile_count: tagged.filter((title) => titles.has(title)).length,
  }));
}

const RECENT_COMMANDS = ["toolbar.link", "more.outline"];
const RECENT_CHAPTERS = [11, 10, 7];

export function sampleSource(
  state: ViewState,
  commands: readonly PaletteCommand[],
): PaletteSource {
  const empty = state === "first";
  const many = state === "many";
  const allChapters = empty ? [] : chapters(many);
  const allDocs = empty ? [] : docs();
  const allProfiles = empty ? [] : profiles(many);
  const labeled = commands.map(labelCommand);
  const recentChapters = RECENT_CHAPTERS.flatMap(
    (number) => allChapters[number - 1] ?? [],
  );
  const current = allChapters[RESUME_CHAPTER - 1];
  return {
    commands: labeled,
    chapters: allChapters,
    docs: allDocs,
    profiles: allProfiles,
    tags: empty ? [] : tags(allProfiles),
    resume: current ? { kind: "resume", target: current } : null,
    recentDocs: [...recentChapters, ...allDocs],
    recentRows: [
      ...labeled.filter(({ command }) =>
        RECENT_COMMANDS.includes(command.code),
      ),
      ...recentChapters.slice(0, 1),
    ],
  };
}
