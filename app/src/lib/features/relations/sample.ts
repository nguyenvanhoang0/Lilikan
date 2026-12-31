// Quan hệ của bản mẫu (phiếu P-E37): quan hệ của P-D08, cảnh gắn thêm vào Chương và bộ 300 quan hệ. Thay đổi giữ trong
// bộ nhớ, tải lại trang thì về như đầu.
import { createSubscriber } from "svelte/reactivity";
import { SAMPLE_WORKSPACE } from "../../samples/workspace";
import type { ViewState } from "../../shell/view-state";
import type { Gender, Kin } from "./family";
import {
  chapterBound,
  openBound,
  presenceAt,
  sceneBound,
  type Bound,
  type ChapterItem,
  type DraftIssue,
  type ProfileItem,
  type Relation,
  type RelationBoard,
  type RelationDraft,
  type RelationType,
  type RemovedRelation,
  type Span,
} from "./relations";
import {
  ADOPTED,
  FAMILY_PEOPLE,
  familyKin,
  familyRelations,
  manyFamily,
  NO_GENDER,
} from "./sample-family";
import { manySkills, sampleRanks, sampleSkills } from "./sample-tools";
import { EXTRA_TYPES, REMOVED_TYPE, sampleTypeId } from "./sample-types";

type SampleData = Omit<RelationBoard, "removed_type_ids" | "kin"> & {
  // Xưng hô tính sẵn theo giới tính đang ghi của Bà Tư.
  readonly kinFor: (gender: Gender | null) => readonly Kin[];
};

const MANY_RELATIONS = 300;
// Cảnh của bộ mẫu chưa có Chương; gắn theo thứ tự trong tệp để ô mốc chọn được tới cảnh.
const SCENES_PER_CHAPTER = 2;

const story = SAMPLE_WORKSPACE.stories.find(
  ({ title }) => title === "Mùa gió chướng",
);

function parseList(json: string | null): string[] {
  const value: unknown = json === null ? [] : JSON.parse(json);
  return Array.isArray(value) ? value.map(String) : [];
}

function storedBound(
  mode: string,
  chapterId: string | null,
  sceneId: string | null,
): Bound {
  if (mode === "chapter" && chapterId) return chapterBound(chapterId);
  if (mode === "scene" && sceneId) return sceneBound(sceneId);
  return openBound(mode === "ongoing" ? "ongoing" : "unknown");
}

function sampleChapters(): ChapterItem[] {
  return SAMPLE_WORKSPACE.chapters
    .filter(({ story_id }) => story_id === story?.story_id)
    .sort((a, b) => a.position_no - b.position_no)
    .map(({ chapter_id, title, chapter_no }, index) => ({
      chapter_id,
      title,
      chapter_no,
      scenes: SAMPLE_WORKSPACE.tl_scenes
        .slice(index * SCENES_PER_CHAPTER, (index + 1) * SCENES_PER_CHAPTER)
        .map((scene) => ({ scene_id: scene.scene_id, title: scene.title })),
    }));
}

function sampleTypes(): Map<string, RelationType> {
  const stored = SAMPLE_WORKSPACE.rel_types.map((type) => ({
    type_id: type.type_id,
    code: type.builtin_code,
    family_no: type.family_no,
    name: type.name,
    inverse_name: type.inverse_name,
    directed: type.directed === 1,
    half_edge: type.half_edge === 1,
    variants: type.variants === null ? null : parseList(type.variants),
    from_types: parseList(type.from_types),
    to_types: parseList(type.to_types),
  }));
  return new Map(
    [...stored, ...EXTRA_TYPES].map((type) => [type.type_id, type]),
  );
}

function workspaceData(): SampleData {
  const { wiki_profiles, wiki_profile_types, wiki_redirects, objects } =
    SAMPLE_WORKSPACE;
  const merged = new Set(
    wiki_redirects.map(({ from_profile_id }) => from_profile_id),
  );
  const storedProfiles = wiki_profiles
    .filter(({ profile_id }) => !merged.has(profile_id))
    .map(({ profile_id, title }) => ({
      profile_id,
      title,
      type_code:
        wiki_profile_types.find((type) => type.profile_id === profile_id)
          ?.type_code ?? "",
    }));
  const profiles = [...storedProfiles, ...FAMILY_PEOPLE];
  const chapters = sampleChapters();
  const spansOf = (relationId: string): Span[] =>
    SAMPLE_WORKSPACE.rel_spans
      .filter(({ relation_id }) => relation_id === relationId)
      .map((span) => ({
        id: span.span_id,
        start: storedBound(
          span.start_mode,
          span.start_chapter_id,
          span.start_scene_id,
        ),
        end: storedBound(span.end_mode, span.end_chapter_id, span.end_scene_id),
      }));
  const archived = new Set(
    objects
      .filter(({ lifecycle }) => lifecycle === "archived")
      .map(({ object_id }) => object_id),
  );
  const stored = SAMPLE_WORKSPACE.rel_relations.map((relation) => ({
    relation_id: relation.relation_id,
    type_id: relation.type_id,
    source_id: relation.source_id,
    target_id: relation.target_id,
    variant: relation.variant,
    spans: spansOf(relation.relation_id),
  }));
  return {
    story: story?.title ?? "",
    chapters,
    profiles: new Map(profiles.map((item) => [item.profile_id, item])),
    types: sampleTypes(),
    relations: [
      ...stored.filter(({ relation_id }) => !archived.has(relation_id)),
      ...familyRelations(
        chapters[0]?.chapter_id ?? "",
        chapters[1]?.chapter_id ?? "",
      ),
    ],
    removed: stored
      .filter(({ relation_id }) => archived.has(relation_id))
      .map((relation) => ({ relation, attitudes: [] })),
    kinFor: familyKin,
    ranks: sampleRanks(chapters),
    skills: sampleSkills(chapters),
  };
}

// Hồ sơ đầu tiên của bộ mẫu có 300 quan hệ với 300 người, đi qua nhiều loại, có cả một loại chỉ ở mức Nâng cao. Hai quan
// hệ đầu là cha, mẹ; cây gia đình 80 người nối qua hai người đó.
function manyData(base: SampleData): SampleData {
  const center = [...base.profiles.keys()][0] ?? "";
  const people: ProfileItem[] = Array.from(
    { length: MANY_RELATIONS },
    (_, index) => ({
      profile_id: `sample-profile-${index + 1}`,
      title: `Người làng ${index + 1}`,
      type_code: "character",
    }),
  );
  const codes = ["like", "sworn", "fear", "protect", "loyal", "oppose"];
  const first = base.chapters[0]?.chapter_id ?? "";
  const family = manyFamily(center, (no) => `sample-profile-${no}`);
  const parents = 2;
  return {
    ...base,
    profiles: new Map([
      ...base.profiles,
      ...people.map((item) => [item.profile_id, item] as const),
    ]),
    relations: [
      ...family.relations.slice(0, parents),
      ...people.slice(parents).map(({ profile_id }, offset): Relation => {
        const index = offset + parents;
        return {
          relation_id: `sample-relation-many-${index + 1}`,
          type_id: sampleTypeId(codes[index % codes.length] ?? "like"),
          source_id: index % 2 ? profile_id : center,
          target_id: index % 2 ? center : profile_id,
          variant: null,
          spans:
            index % 3
              ? []
              : [
                  {
                    id: `sample-span-many-${index + 1}`,
                    start: chapterBound(first),
                    end: openBound("ongoing"),
                  },
                ],
        };
      }),
      ...family.relations.slice(parents),
    ],
    kinFor: () => family.kin,
    skills: manySkills(base.skills),
    removed: [],
  };
}

export class RelationSampleStore {
  readonly #data: SampleData;
  // Các cạnh cha mẹ dựng sẵn làm ca vòng mẫu; gỡ một cạnh thì ca đó không còn.
  readonly #parents: readonly Relation[];
  #relations: readonly Relation[];
  #removed: readonly RemovedRelation[];
  #gender: Gender | null = null;
  #removedTypes: ReadonlySet<string> = new Set([REMOVED_TYPE.type_id]);
  #added = 0;
  #board: RelationBoard | null = null;
  #notify: () => void = () => undefined;
  #subscribe = createSubscriber((update) => {
    this.#notify = update;
  });

  constructor(data: SampleData) {
    this.#data = data;
    this.#relations = data.relations;
    this.#removed = data.removed;
    this.#parents = data.relations.filter(
      ({ type_id }) => data.types.get(type_id)?.code === "parent",
    );
  }

  board(): RelationBoard {
    this.#subscribe();
    this.#board ??= this.#build();
    return this.#board;
  }

  #build(): RelationBoard {
    const live = new Set(this.#relations);
    // Đường đi chạm một quan hệ vừa gỡ hay vừa sửa thì xưng hô chưa tính lại được ở bản mẫu.
    const same = new Set(
      this.#data.relations
        .filter((relation) => live.has(relation))
        .map(({ relation_id }) => relation_id),
    );
    return {
      ...this.#data,
      kin: this.#data
        .kinFor(this.#gender)
        .filter(({ via }) => via.every((id) => same.has(id))),
      relations: this.#relations,
      removed: this.#removed,
      removed_type_ids: this.#removedTypes,
    };
  }

  #refresh(): void {
    this.#board = null;
    this.#notify();
  }

  // Trả về việc hoàn tác. Chỉ thay đổi mới nhất còn nút Hoàn tác nên đặt lại cả danh sách là đúng các hàng đã đụng.
  #apply(
    relations: readonly Relation[],
    removed: readonly RemovedRelation[] = this.#removed,
    gender: Gender | null = this.#gender,
  ): () => void {
    const previous = [this.#relations, this.#removed, this.#gender] as const;
    this.#relations = relations;
    this.#removed = removed;
    this.#gender = gender;
    this.#refresh();
    return () => {
      [this.#relations, this.#removed, this.#gender] = previous;
      this.#refresh();
    };
  }

  // Chỉ hai ca dựng sẵn của phiếu, không phải luật: Hạnh đã đủ hai cha mẹ ruột, và Ông Sáu là ông của Hạnh.
  check(draft: RelationDraft): DraftIssue | null {
    if (this.#data.types.get(draft.type_id)?.code !== "parent") return null;
    const live = this.#parents.filter((parent) =>
      this.#relations.some(
        ({ relation_id }) => relation_id === parent.relation_id,
      ),
    );
    const parentsOf = (id: string) =>
      live.filter(({ target_id }) => target_id === id);
    const births = this.#relations.filter(
      ({ type_id, target_id, variant }) =>
        type_id === draft.type_id &&
        target_id === draft.target_id &&
        variant !== ADOPTED,
    );
    if (draft.variant !== ADOPTED && births.length >= 2)
      return { field: "type_id", reason: "max_count_exceeded" };
    const grandparent = parentsOf(draft.source_id).some(({ source_id }) =>
      parentsOf(source_id).some(
        ({ source_id: elder }) => elder === draft.target_id,
      ),
    );
    return grandparent ? { field: "target_id", reason: "cycle" } : null;
  }

  // Người đã có vợ hoặc chồng ở một Chương mà bản nháp cũng có hiệu lực. Vẫn thêm được, màn chỉ nhắc.
  marriedAlready(draft: RelationDraft): string | null {
    const { types, chapters } = this.#data;
    if (types.get(draft.type_id)?.code !== "spouse") return null;
    const ends = [draft.source_id, draft.target_id];
    const other = this.#relations.find(
      ({ type_id, source_id, target_id, spans }) =>
        type_id === draft.type_id &&
        (ends.includes(source_id) || ends.includes(target_id)) &&
        chapters.some(({ chapter_id }) =>
          [spans, draft.spans].every(
            (item) =>
              presenceAt(chapters, item, chapterBound(chapter_id)) !== "absent",
          ),
        ),
    );
    if (!other) return null;
    return ends.includes(other.source_id) ? other.source_id : other.target_id;
  }

  setGender(profileId: string, gender: Gender): () => void {
    return profileId === NO_GENDER
      ? this.#apply(this.#relations, this.#removed, gender)
      : () => undefined;
  }

  add(draft: RelationDraft): () => void {
    this.#added += 1;
    return this.#apply([
      ...this.#relations,
      { ...draft, relation_id: `sample-relation-new-${this.#added}` },
    ]);
  }

  setSpans(relationId: string, spans: readonly Span[]): () => void {
    return this.#apply(
      this.#relations.map((item) =>
        item.relation_id === relationId ? { ...item, spans } : item,
      ),
    );
  }

  remove(relationId: string, attitudeIds: readonly string[]): () => void {
    const relation = this.#relations.find(
      ({ relation_id }) => relation_id === relationId,
    );
    if (!relation) return () => undefined;
    const attitudes = this.#relations.filter(({ relation_id }) =>
      attitudeIds.includes(relation_id),
    );
    const gone = [relation, ...attitudes];
    return this.#apply(
      this.#relations.filter((item) => !gone.includes(item)),
      [{ relation, attitudes }, ...this.#removed],
    );
  }

  restore(relationId: string): () => void {
    const entry = this.#removed.find(
      ({ relation }) => relation.relation_id === relationId,
    );
    if (!entry) return () => undefined;
    return this.#apply(
      [...this.#relations, entry.relation, ...entry.attitudes],
      this.#removed.filter((item) => item !== entry),
    );
  }

  restoreType(typeId: string): void {
    this.#removedTypes = new Set(
      [...this.#removedTypes].filter((id) => id !== typeId),
    );
    this.#refresh();
  }
}

const stores = new Map<ViewState, RelationSampleStore>();

// Một sổ cho mỗi tình huống, để sang hồ sơ khác vẫn thấy thay đổi vừa làm.
export function sampleStore(state: ViewState): RelationSampleStore {
  const kept = stores.get(state);
  if (kept) return kept;
  const base = workspaceData();
  const data =
    state === "many"
      ? manyData(base)
      : state === "first"
        ? { ...base, relations: [], removed: [], kinFor: () => [] }
        : base;
  const store = new RelationSampleStore(data);
  stores.set(state, store);
  return store;
}

// Hồ sơ đã gộp thì mở hồ sơ giữ lại.
export function resolveProfile(id: string | null): string | null {
  return (
    SAMPLE_WORKSPACE.wiki_redirects.find(
      ({ from_profile_id }) => from_profile_id === id,
    )?.to_profile_id ?? id
  );
}
