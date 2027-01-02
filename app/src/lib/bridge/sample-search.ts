import { SAMPLE_WORKSPACE } from "../samples/workspace";
import { foldVi } from "../text/fold-vi";
import type { ContextId } from "../types/gen/ContextId";
import type { DocId } from "../types/gen/DocId";
import type { StoryId } from "../types/gen/StoryId";
import type { VolumeId } from "../types/gen/VolumeId";
import { PARAMS } from "../types/gen/params";
import { fail, wrapSampleCommands } from "./sample-commands";
import type {
  DocKindFilter,
  DocResult,
  SearchHint,
  SearchInput,
  SearchQuery,
  SearchScope,
  SearchCommands,
  ScopeChapter,
  ScopeOption,
  TargetResult,
  WikiProfile,
  WikiType,
} from "./search";
import {
  contextOption,
  docOption,
  volumeOption,
  withStoryScopes,
} from "./search";
import { phraseRange } from "./search-matches";

const sampleStory = SAMPLE_WORKSPACE.stories[0];
const libraryContext = SAMPLE_WORKSPACE.library_context_id;
const mainVolume = SAMPLE_WORKSPACE.volumes[0];
const mainDoc = SAMPLE_WORKSPACE.docs[0];
const libraryDoc = SAMPLE_WORKSPACE.docs[1];
const changedRevision = "00000000-0000-4000-8000-000000002900";

interface SampleDoc {
  id: DocId;
  title: string;
  contextId: ContextId;
  volumeId: VolumeId | null;
  volumeTitle: string | null;
  kind: DocKindFilter;
  archived?: boolean;
  position: number;
  paragraphs: string[];
  rev: string;
  // Tiêu đề khớp thì lõi trả thêm một dòng có segment_key rỗng, không tính vào counts.segments.
  titleHit?: boolean;
}

function sampleId(number: number) {
  return `00000000-0000-4000-8000-${String(number).padStart(12, "0")}`;
}

const firstVolume = { id: sampleId(2700) as VolumeId, title: "Quyển 1" };
const sampleDocs: SampleDoc[] = [
  {
    id: mainDoc.doc_id,
    title: mainDoc.title,
    contextId: mainDoc.context_id,
    volumeId: mainVolume.volume_id,
    volumeTitle: mainVolume.title,
    kind: "chapter",
    position: 7,
    rev: mainDoc.rev,
    paragraphs: [
      "🧑‍🚀 山 Ông Sáu đứng đợi bên cầu, mắt nhìn con nước.",
      "Ông Sáu nghe người giữ bến gọi.",
      "Đến tối, chú Sáu mới quay lại.",
      "Dưới bến, ông ông ông Sáu cất tiếng gọi.",
      ...Array.from(
        { length: 11 },
        (_, index) => `Ông Sáu chép dòng thứ ${index + 5} vào sổ.`,
      ),
    ],
  },
  ...Array.from({ length: 20 }, (_, index): SampleDoc => ({
    id: sampleId(2701 + index) as DocId,
    // Một nửa chưa đặt tên, như kho của tác giả đăng theo số Chương.
    title: index % 2 ? `Bến thứ ${8 + index}` : "",
    contextId: sampleStory.context_id,
    volumeId: index < 8 ? mainVolume.volume_id : firstVolume.id,
    volumeTitle: index < 8 ? mainVolume.title : firstVolume.title,
    kind: "chapter",
    position: 8 + index,
    rev: sampleId(2801 + index),
    paragraphs:
      index === 19
        ? ["Một buổi sớm vắng lặng bên bến."]
        : [
            "Ông Sáu về bờ khi nước lên.",
            "Đến trưa, ông Sáu mang lưới ra phơi.",
          ],
  })),
  {
    id: sampleId(2739) as DocId,
    title: "Chương đã lưu trữ",
    contextId: sampleStory.context_id,
    volumeId: mainVolume.volume_id,
    volumeTitle: mainVolume.title,
    kind: "chapter",
    archived: true,
    position: 29,
    rev: sampleId(2839),
    paragraphs: ["Ông Sáu giữ lá thư ở bến."],
  },
  {
    id: sampleId(2740) as DocId,
    title: "Nháp ở bến",
    contextId: sampleStory.context_id,
    volumeId: null,
    volumeTitle: null,
    kind: "draft",
    position: 28,
    rev: sampleId(2840),
    paragraphs: ["Ông Sáu đã về bến."],
  },
  {
    id: libraryDoc.doc_id,
    title: libraryDoc.title,
    contextId: libraryContext,
    volumeId: null,
    volumeTitle: null,
    kind: "draft",
    position: 1,
    rev: libraryDoc.rev,
    paragraphs: ["Ông Sáu qua Bến Gió từ sáng."],
  },
];

// `search_size=large`: 361 đoạn trong 96 của 110 Chương. Xếp theo độ khớp thì 100 dòng đầu chỉ chạm 85 Chương,
// và Chương 1 chỉ có một trong năm đoạn (HD-92). `search_size=titles`: 95 đoạn cộng 10 dòng tiêu đề.
function crowdedDocs(size: string | null): SampleDoc[] | null {
  if (size !== "large" && size !== "titles") return null;
  const large = size === "large";
  return Array.from({ length: large ? 110 : 19 }, (_, index): SampleDoc => {
    const segments = !large
      ? 5
      : index >= 96
        ? 0
        : index === 0
          ? 5
          : index <= 71
            ? 4
            : 3;
    // Chỗ khớp càng xa đầu đoạn thì hạng càng thấp.
    const late = large && index >= 85;
    return {
      id: sampleId(5000 + index) as DocId,
      title: large ? "" : `Hạnh qua bến ${index + 1}`,
      contextId: sampleStory.context_id,
      volumeId: index < 55 ? mainVolume.volume_id : firstVolume.id,
      volumeTitle: index < 55 ? mainVolume.title : firstVolume.title,
      kind: "chapter",
      position: index + 1,
      rev: sampleId(6000 + index),
      titleHit: !large && index < 10,
      paragraphs: segments
        ? Array.from({ length: segments }, (_, order) => {
            const far = late || (large && index === 0 && order > 0);
            const lead = "xa ".repeat(far ? order + 5 : order);
            return `${lead}Hạnh ra bến lần ${order + 1}.`;
          })
        : ["Bến vắng."],
    };
  });
}

const profiles: WikiProfile[] = [
  {
    id: sampleId(2751),
    title: "Ông Sáu",
    summary: "Người giữ bến đò ở Bến Gió.",
    typeCode: "character",
    aliases: ["chú Sáu", "ông lái đò"],
  },
  {
    id: sampleId(2752),
    title: "Bến Gió",
    summary: "Bến đò ở hạ lưu.",
    typeCode: "place",
    aliases: [],
  },
  {
    id: sampleId(2753),
    title: "Bộ pháp qua sông",
    summary: "Bộ pháp được truyền ở Bến Gió.",
    typeCode: sampleId(2754),
    aliases: [],
  },
];

const typeCatalog: WikiType[] = [
  ...[
    "character",
    "creature",
    "item",
    "place",
    "organization",
    "term",
    "system",
  ].map((code) => ({ code })),
  { code: sampleId(2754), title: "Công pháp" },
];

function inScope(doc: SampleDoc, scope: SearchScope) {
  if (doc.contextId !== scope.context_id) return false;
  if (scope.kind === "volume") return doc.volumeId === scope.volume_id;
  if (scope.kind === "doc") return doc.id === scope.doc_id;
  return true;
}

function searchDrafts(
  available: SampleDoc[],
  req: SearchQuery,
  input: SearchInput,
) {
  const docs = available.filter(
    (doc) => !doc.archived && inScope(doc, req.scope),
  );
  const rows: DocResult[] = [];
  const chapters: ScopeChapter[] = [];
  let titleRows = 0;
  let chaptersMatched = 0;
  let draftsMatched = 0;
  let chaptersInScope = 0;
  const coverage = new Map<
    VolumeId | null,
    { id: VolumeId | null; title: string | null; chapters: number }
  >();
  for (const doc of docs) {
    // Mẫu số tính trên phạm vi Chương chưa Lưu trữ, trước điều kiện Loại bản thảo.
    if (doc.kind === "chapter") {
      chaptersInScope += 1;
      const volume = coverage.get(doc.volumeId) ?? {
        id: doc.volumeId,
        title: doc.volumeTitle,
        chapters: 0,
      };
      volume.chapters += 1;
      coverage.set(doc.volumeId, volume);
      chapters.push({
        docId: doc.id,
        title: doc.title,
        chapterNo: doc.position,
        position: doc.position,
        volumeId: doc.volumeId,
        volumeTitle: doc.volumeTitle,
      });
    }
    if (req.doc_kinds.length && !req.doc_kinds.includes(doc.kind)) continue;
    const start = rows.length;
    for (const [index, excerpt] of doc.paragraphs.entries()) {
      const direct = phraseRange(excerpt, req.query, input.matchMode);
      const alias = input.aliases?.reduce<[number, number] | null>(
        (first, term) => {
          const found = phraseRange(excerpt, term, input.matchMode);
          return found && (!first || found[0] < first[0]) ? found : first;
        },
        null,
      );
      const viaAlias = Boolean(alias && (!direct || alias[0] < direct[0]));
      const range = viaAlias ? alias : direct;
      if (!range) continue;
      rows.push({
        hit: {
          source_part: "n3",
          source_kind: "doc",
          source_id: doc.id,
          context_id: doc.contextId,
          revision_id: doc.rev,
          segment_key: `/content/${index}`,
          excerpt,
          match_utf16: range,
          title: doc.title,
          volume_title: doc.volumeTitle,
          chapter_title: doc.kind === "chapter" ? doc.title : null,
        },
        kind: doc.kind,
        chapterNo: doc.kind === "chapter" ? doc.position : null,
        position: doc.position,
        rank: range[0],
        volumeId: doc.volumeId,
        match: viaAlias ? "alias" : input.matchMode,
      });
    }
    if (doc.titleHit && rows.length > start) {
      titleRows += 1;
      rows.push({
        ...rows[start],
        hit: {
          ...rows[start].hit,
          segment_key: "",
          excerpt: doc.title,
          match_utf16: null,
        },
        rank: -1,
      });
    }
    if (rows.length > start) {
      if (doc.kind === "chapter") chaptersMatched += 1;
      else draftsMatched += 1;
    }
  }
  const segments = rows.length - titleRows;
  const cap = PARAMS.hieu_nang.tim_tran_dem;
  const capped = segments > cap;
  return {
    // Quá giới hạn thì lõi giữ các dòng có hạng cao nhất.
    rows:
      rows.length > req.limit
        ? rows.sort((a, b) => a.rank - b.rank).slice(0, req.limit)
        : rows,
    counts: {
      segments: capped ? cap : segments,
      chapters_matched: capped ? 0 : chaptersMatched,
      chapters_in_scope: chaptersInScope,
      drafts_matched: capped ? 0 : draftsMatched,
    },
    counts_capped: capped,
    volumes: [...coverage.values()],
    chapters,
  };
}

// Các Quyển của Truyện mẫu và Chương đang mở.
function storyScopes(storyId: StoryId, hint: SearchHint): ScopeOption[] {
  const story = SAMPLE_WORKSPACE.stories.find(
    ({ story_id }) => story_id === storyId,
  );
  if (!story) return [];
  const owner = { kind: "story", id: storyId } as const;
  const chapter = sampleDocs.find(
    ({ id, kind, contextId }) =>
      id === hint.target?.doc_id &&
      kind === "chapter" &&
      contextId === story.context_id,
  );
  const openVolume = hint.volumeId ?? chapter?.volumeId;
  const volumes =
    storyId === sampleStory.story_id
      ? [{ id: mainVolume.volume_id, title: mainVolume.title }, firstVolume]
      : [];
  const parts = volumes.map(({ id, title }) =>
    volumeOption(story.context_id, id, {
      title,
      owner,
      current: id === openVolume,
    }),
  );
  if (chapter)
    parts.push(
      docOption(
        "doc",
        { context_id: story.context_id, doc_id: chapter.id },
        {
          title: chapter.title,
          chapterNo: chapter.position,
          owner,
          current: true,
        },
      ),
    );
  return parts;
}

export function sampleSearchCommands(params: URLSearchParams): SearchCommands {
  const scenario = params.get("search_target");
  const statusParam = params.get("search_index");
  const docs = crowdedDocs(params.get("search_size")) ?? sampleDocs;
  const building = statusParam === "building";
  let rebuilding = statusParam === "rebuilding";
  let generation =
    rebuilding || building || ["missing", "waiting"].includes(statusParam ?? "")
      ? null
      : 1;
  // `stalled`: kẹt 1,5 giây rồi tự hết; `stuck`: kẹt mãi.
  const stalledUntil =
    statusParam === "stuck"
      ? Infinity
      : statusParam === "stalled"
        ? Date.now() + 1500
        : 0;
  const updatingUntil =
    building || statusParam === "updating" ? Date.now() + 1500 : 0;
  let rebuildEndsAt = 0;

  const commands: SearchCommands = {
    searchScopes({ chosen, ...hint }) {
      const { stories } = SAMPLE_WORKSPACE;
      const { target } = hint;
      const openStory = stories.find(({ story_id, context_id }) =>
        hint.storyId
          ? story_id === hint.storyId
          : context_id === target?.context_id,
      );
      const options = stories.map(({ story_id, context_id, title }) =>
        contextOption("story", context_id, {
          title,
          owner: { kind: "story", id: story_id },
          current: story_id === openStory?.story_id,
          storyId: story_id,
        }),
      );
      const owner = {
        kind: "library",
        id: SAMPLE_WORKSPACE.library_id,
      } as const;
      if (target?.context_id === libraryContext)
        options.unshift(
          docOption("draft", target, { title: "", owner, current: true }),
        );
      options.push(
        contextOption("library", libraryContext, { title: "", owner }),
      );
      const first =
        target?.context_id === libraryContext
          ? undefined
          : sampleStory.story_id;
      const story = chosen ?? openStory?.story_id ?? first;
      return Promise.resolve(
        story
          ? withStoryScopes(options, story, storyScopes(story, hint))
          : options,
      );
    },
    searchStoryScopes({ story_id, hint }) {
      return Promise.resolve(storyScopes(story_id, hint));
    },
    verRevisionGet({ doc_id, revision_id }) {
      const doc = docs.find(({ id }) => id === doc_id);
      if (!doc || (scenario === "pruned" && revision_id === doc.rev))
        fail("notfound.object");
      return Promise.resolve({
        content: {
          type: "doc",
          content: doc.paragraphs.map((text) => ({
            type: "paragraph",
            content: text ? [{ type: "text", text }] : [],
          })),
        },
      });
    },
    searchQuery(req) {
      return Promise.resolve(searchDrafts(docs, req, req));
    },
    findByName(req) {
      const relevant =
        req.scope_id === sampleStory.story_id
          ? profiles.filter(
              ({ typeCode }) =>
                !req.types.length || req.types.includes(typeCode),
            )
          : [];
      const needle = foldVi(req.text.trim());
      const names = relevant.flatMap(({ title, aliases, id }) =>
        [title, ...aliases, ...aliases].flatMap((name, index) => {
          if (foldVi(name) !== needle) return [];
          return [
            {
              profile_id: id,
              matched_text: name,
              role: index === 0 ? ("primary" as const) : ("alias" as const),
              exact: name.toLowerCase() === req.text.toLowerCase(),
            },
          ];
        }),
      );
      return Promise.resolve({
        names: names.slice(0, req.limit),
        profiles: relevant,
      });
    },
    wikiTypes() {
      return Promise.resolve(typeCatalog);
    },
    searchStatus() {
      if (rebuildEndsAt > 0 && Date.now() >= rebuildEndsAt) {
        generation = 1;
        rebuilding = false;
        rebuildEndsAt = 0;
      }
      if (building && Date.now() >= updatingUntil) generation = 1;
      return Promise.resolve({
        index: {
          generation,
          updating: Date.now() < updatingUntil,
          stalled: Date.now() < stalledUntil,
          analyzer_version: generation,
        },
        rebuilding,
      });
    },
    searchIndexRebuild({ op_id }) {
      if (!rebuilding) {
        rebuilding = true;
        rebuildEndsAt = Date.now() + 2000;
      }
      return Promise.resolve({ job_id: op_id });
    },
    searchTargetResolve({ hit, version }) {
      const doc_id = hit.source_id;
      const tip = version === "main_tip";
      const changed = ["changed", "pruned", "moved"].includes(scenario ?? "");
      const mainRevision = changed ? changedRevision : hit.revision_id;
      let target: TargetResult;
      if (scenario === "deleted") {
        target = {
          status: "bi_xoa",
          doc_id,
          revision_id: null,
          position: null,
        };
      } else if (!tip && scenario === "pruned") {
        target = {
          status: "ban_cu_da_don",
          doc_id,
          revision_id: null,
          position: null,
        };
      } else if (!tip && scenario === "moved") {
        fail("notfound.object");
      } else {
        target = {
          status: changed && tip ? "da_doi" : "khop",
          doc_id,
          revision_id: tip ? mainRevision : hit.revision_id,
          position:
            (changed && tip && scenario === "moved") || !hit.segment_key
              ? { kind: "start" }
              : {
                  kind: "segment",
                  segment_key: hit.segment_key,
                  offset_utf16: hit.match_utf16?.[0] ?? 0,
                },
        };
      }
      return Promise.resolve({
        target,
        mainRevision: scenario === "deleted" ? null : mainRevision,
      });
    },
  };
  // `waiting`: như app thật, không có lệnh dựng chỉ mục.
  if (statusParam === "waiting") delete commands.searchIndexRebuild;
  return wrapSampleCommands(commands);
}
