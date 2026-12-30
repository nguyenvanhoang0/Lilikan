// Dữ kiện theo mốc của bản mẫu (phiếu P-E24): sáu bản ghi của P-D07 cùng hai bản ghi cho biên mất và biên chưa rõ.
// Thay đổi giữ trong bộ nhớ, tải lại trang thì về như đầu.
import { createSubscriber } from "svelte/reactivity";
import { SAMPLE_WORKSPACE } from "../../samples/workspace";
import type { ViewState } from "../../shell/view-state";
import type {
  Attribute,
  Bound,
  ChapterColumn,
  ColumnGroup,
  EditFields,
  FactBoard,
  FactItem,
  ProfileItem,
  RecordFields,
} from "./facts";
import { buildRows, editFact, recordFrom } from "./sample-bands";

interface Volume {
  readonly volume_id: string;
  readonly title: string;
}

interface SampleData {
  readonly chapters: readonly (ChapterColumn & { volume: Volume | null })[];
  readonly profiles: readonly ProfileItem[];
  readonly facts: readonly FactItem[];
}

const MANY_PROFILES = 100;
const MANY_CHAPTERS = 300;
const VOLUME_SIZE = 30;

const ATTRIBUTES: readonly Attribute[] = [
  { code: "nghe", name: "Nghề" },
  { code: "dang_o", name: "Đang ở" },
  { code: "nguoi_giu", name: "Người giữ" },
];

const ONGOING: Bound = { mode: "ongoing", chapter_id: null };
const UNKNOWN: Bound = { mode: "unknown", chapter_id: null };

function atChapter(chapter_id: string): Bound {
  return { mode: "chapter", chapter_id };
}

const story = SAMPLE_WORKSPACE.stories.find(
  ({ title }) => title === "Mùa gió chướng",
);

function storedBound(mode: string, chapterId: string | null): Bound {
  if (mode === "chapter" && chapterId) return atChapter(chapterId);
  return mode === "ongoing" ? ONGOING : UNKNOWN;
}

function parseValue(json: string): string | null {
  const value: unknown = JSON.parse(json);
  return typeof value === "string" ? value : null;
}

function profileByName(profiles: readonly ProfileItem[], name: string): string {
  return profiles.find(({ title }) => title === name)?.profile_id ?? "";
}

function workspaceData(): SampleData {
  const { volumes, wiki_profiles, wiki_profile_types, wiki_redirects } =
    SAMPLE_WORKSPACE;
  const chapters = SAMPLE_WORKSPACE.chapters
    .filter(({ story_id }) => story_id === story?.story_id)
    .sort((a, b) => a.position_no - b.position_no)
    .map(({ chapter_id, title, chapter_no, volume_id }) => ({
      chapter_id,
      title,
      chapter_no,
      volume: volumes.find((volume) => volume.volume_id === volume_id) ?? null,
    }));
  const merged = new Set(
    wiki_redirects.map(({ from_profile_id }) => from_profile_id),
  );
  const profiles = wiki_profiles
    .filter(({ profile_id }) => !merged.has(profile_id))
    .map(({ profile_id, title }) => ({
      profile_id,
      title,
      type_code:
        wiki_profile_types.find((type) => type.profile_id === profile_id)
          ?.type_code ?? "",
    }));
  const stored = SAMPLE_WORKSPACE.moc_fact_states.map((fact) => ({
    fact_id: fact.fact_id,
    profile_id: fact.profile_id,
    attribute_code: fact.attribute_code,
    value: parseValue(fact.value),
    start: storedBound(fact.start_mode, fact.start_chapter_id),
    end: storedBound(fact.end_mode, fact.end_chapter_id),
  }));
  const first = atChapter(chapters[0]?.chapter_id ?? "");
  // Hai hàng chưa có bản ghi nào trong P-D07, để ba hàng kia giữ đúng băng.
  const extra: FactItem[] = [
    {
      fact_id: "sample-fact-lost-chapter",
      profile_id: profileByName(profiles, "Hạnh"),
      attribute_code: "nghe",
      value: "chép sổ ghe",
      start: first,
      end: atChapter("sample-chapter-gone"),
    },
    {
      fact_id: "sample-fact-unknown-end",
      profile_id: profileByName(profiles, "Ông Sáu"),
      attribute_code: "dang_o",
      value: "nhà sau bến",
      start: first,
      end: UNKNOWN,
    },
  ];
  return { chapters, profiles, facts: [...stored, ...extra] };
}

function manyData(): SampleData {
  const volumes = Array.from(
    { length: MANY_CHAPTERS / VOLUME_SIZE },
    (_, index) => ({
      volume_id: `sample-volume-${index + 1}`,
      title: `Quyển ${index + 1}`,
    }),
  );
  const chapters = Array.from({ length: MANY_CHAPTERS }, (_, index) => ({
    chapter_id: `sample-chapter-${index + 1}`,
    title: `Chặng ${index + 1}`,
    chapter_no: index + 1,
    volume: volumes[Math.floor(index / VOLUME_SIZE)] ?? null,
  }));
  const profiles = Array.from({ length: MANY_PROFILES }, (_, index) => ({
    profile_id: `sample-profile-${index + 1}`,
    title: `Người làng ${index + 1}`,
    type_code: "character",
  }));
  const jobs = ["chài lưới", "lái đò", "buôn ghe", "giữ bến"];
  const facts = profiles.flatMap(({ profile_id }, owner) =>
    ["nghe", "dang_o"].flatMap((attribute_code, kind) => {
      // Độ dài đoạn khác nhau theo hồ sơ để băng không thẳng hàng.
      const step = 17 + ((owner * 7 + kind * 11) % 40);
      const starts = chapters.filter((_, index) => index % step === 0);
      return starts.map(({ chapter_id }, index) => {
        const next = starts[index + 1];
        return {
          fact_id: `${profile_id}-${attribute_code}-${index}`,
          profile_id,
          attribute_code,
          value:
            kind === 0
              ? (jobs[(owner + index) % jobs.length] ?? null)
              : `xóm ${((owner + index) % 9) + 1}`,
          start: atChapter(chapter_id),
          end: next ? atChapter(next.chapter_id) : ONGOING,
        };
      });
    }),
  );
  return { chapters, profiles, facts };
}

function columnGroups(chapters: SampleData["chapters"]): ColumnGroup[] {
  const groups: ColumnGroup[] = [];
  chapters.forEach(({ volume }, index) => {
    const last = groups.at(-1);
    const volume_id = volume?.volume_id ?? null;
    if (last?.volume_id === volume_id)
      groups[groups.length - 1] = { ...last, to: index + 1 };
    else
      groups.push({
        volume_id,
        title: volume?.title ?? null,
        from: index,
        to: index + 1,
      });
  });
  return groups;
}

export class FactSampleStore {
  readonly #data: SampleData;
  readonly #chapterIds: readonly string[];
  readonly #groups: readonly ColumnGroup[];
  #facts: readonly FactItem[];
  #added = 0;
  #board: FactBoard | null = null;
  #notify: () => void = () => undefined;
  #subscribe = createSubscriber((update) => {
    this.#notify = update;
  });

  constructor(data: SampleData) {
    this.#data = data;
    this.#facts = data.facts;
    this.#chapterIds = data.chapters.map(({ chapter_id }) => chapter_id);
    this.#groups = columnGroups(data.chapters);
  }

  board(): FactBoard {
    this.#subscribe();
    this.#board ??= {
      story_id: story?.story_id ?? "",
      chapters: this.#data.chapters,
      groups: this.#groups,
      attributes: ATTRIBUTES,
      profiles: this.#data.profiles,
      facts: new Map(this.#facts.map((fact) => [fact.fact_id, fact])),
      rows: buildRows(
        this.#facts,
        this.#data.profiles.map(({ profile_id }) => profile_id),
        ATTRIBUTES.map(({ code }) => code),
        this.#chapterIds,
      ),
    };
    return this.#board;
  }

  #set(facts: readonly FactItem[]): void {
    this.#facts = facts;
    this.#board = null;
    this.#notify();
  }

  // Trả về việc hoàn tác. Chỉ thay đổi mới nhất còn nút Hoàn tác nên đặt lại cả danh sách là đúng các hàng đã đụng.
  #apply(facts: readonly FactItem[]): () => void {
    const previous = this.#facts;
    this.#set(facts);
    return () => this.#set(previous);
  }

  // `null` khi đã có nhiều bản ghi bắt đầu ở đúng Chương đó.
  record(fields: RecordFields): (() => void) | null {
    const result = recordFrom(
      this.#facts,
      fields,
      this.#chapterIds,
      `sample-fact-new-${this.#added + 1}`,
    );
    if (!result) return null;
    this.#added += 1;
    return this.#apply(result.facts);
  }

  edit(factId: string, fields: EditFields): () => void {
    return this.#apply(editFact(this.#facts, factId, fields));
  }

  remove(factId: string): () => void {
    return this.#apply(this.#facts.filter(({ fact_id }) => fact_id !== factId));
  }
}

// Mỗi lần đổi tình huống là một sổ mới.
export function sampleStore(state: ViewState): FactSampleStore {
  if (state === "many") return new FactSampleStore(manyData());
  const data = workspaceData();
  return new FactSampleStore(state === "first" ? { ...data, facts: [] } : data);
}
