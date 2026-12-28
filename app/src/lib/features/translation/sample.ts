// Bản mẫu của Đối chiếu bản dịch (phiếu P-B86), không dùng trong app thật. Thay đổi là hàm thuần trên một trạng
// thái trong bộ nhớ, tính `status` như lõi (`m10_tr/comparison.rs`) để phiếu nối lệnh chỉ thay nguồn.
import type { DocContent } from "../../editor/create-editor";
import { SAMPLE_WORKSPACE } from "../../samples/workspace";
import type { ActiveSource } from "../../types/gen/ActiveSource";
import type { DocId } from "../../types/gen/DocId";
import type { SourceStatus } from "../../types/gen/SourceStatus";
import {
  currentPoint,
  sourcePoint,
  type Comparison,
  type Original,
  type OriginalVersion,
  type Revision,
  type SourcePoint,
  type TranslationVersion,
  type UnlinkedDraft,
} from "./model";

// Nguồn của một bản dịch như lõi lưu; phiên bản và trạng thái tính lúc đọc.
interface Binding {
  readonly bindingId: string;
  readonly revisionId: string;
  readonly reviewed: boolean;
}

interface StoredTranslation {
  readonly docId: DocId;
  readonly versionId: string;
  readonly versionNo: number;
  readonly label: string | null;
  readonly title: string;
  readonly languageTag: string;
  readonly content: DocContent;
  readonly binding: Binding;
}

interface StoredDraft extends UnlinkedDraft {
  readonly content: DocContent;
}

export interface SampleState {
  readonly original: Original;
  readonly translations: readonly StoredTranslation[];
  readonly drafts: readonly StoredDraft[];
}

// Ngôn ngữ chọn được ở «Tạo bản dịch…». Có cả tiếng Việt để thấy câu chặn cùng ngôn ngữ.
export const SAMPLE_LANGUAGES: readonly string[] = [
  "en",
  "ja",
  "ko",
  "zh",
  "fr",
  "de",
  "es",
  "th",
  "vi",
];

function text(prefix: string, lines: readonly string[]): DocContent {
  return {
    type: "doc",
    content: lines.map((line, index) => ({
      type: "paragraph",
      attrs: { id: `${prefix}${index + 1}` },
      content: [{ type: "text", text: line }],
    })),
  };
}

const VI_LINES = [
  "Hạnh nghe tiếng mái chèo chạm thành ghe ở Bến Gió. Cô cất lá thư vào túi áo.",
  "Gió chướng về sớm năm ấy. Ông Sáu đứng đợi ở đầu cầu, tay giữ ngọn đèn trên mũi ghe.",
  "Hạnh định hỏi, nhưng ông đã giơ tay ra hiệu im lặng. Gió thổi tắt ngọn đèn dầu.",
  "Khi ngọn đèn tắt, cô nghe tiếng ông gọi từ phía bến cũ. Tiếng nước chạm mạn đò đều như nhịp thở.",
  "Bờ đối diện chỉ còn mấy cây cọc mục. Hồi nhỏ, cha vẫn buộc ghe ở cây cọc thứ ba, nơi sợi dây mòn thành một vệt trắng.",
  "«Con về một mình hả?» Ông hỏi mà không quay lại. Cô gật đầu, rồi nhớ ra trời tối, ông không thấy được.",
  "Con đò lùi khỏi bến. Dưới sàn, mấy trái dừa khô lăn qua lăn lại, chạm vào chân cô.",
  "Ra tới giữa sông, ông Sáu ngừng chèo. Hai người ngồi nghe gió, như thể gió sắp nói điều gì.",
  "«Cha con có gởi cái này.» Ông đưa cô một gói giấy dầu, buộc bằng sợi lạt đã giòn.",
  "Hạnh không mở. Cô đặt gói giấy cạnh lá thư, hai thứ nằm sát nhau trong túi áo ướt.",
  "Bên kia cầu, đèn chài lần lượt sáng. Có tiếng ai gọi con về ăn cơm, giọng kéo dài trên mặt nước.",
  "Ông Sáu chống sào. Con đò quay mũi về phía ánh đèn, chậm rãi, như đã quen đường từ lâu lắm.",
] as const;

const EN_LINES = [
  "Hanh heard the wind sweep across the Wind Wharf bridge. Old Sau was waiting by the last ferry.",
  "The monsoon wind came early that year. He stood at the head of the bridge, steadying the lantern on the bow.",
  "Hanh meant to ask, but he had already raised a hand for silence. The wind blew the oil lamp out.",
  "When the lantern went out, she heard him call from the old pier. Water tapped the hull, even as breathing.",
  "Only a few rotten posts were left on the far bank. When she was small, her father used to tie the boat to the third one.",
  "“Did you come back alone?” he asked without turning round. She nodded, then remembered he could not see her in the dark.",
  "The ferry backed away from the pier. Under the boards a few dry coconuts rolled to and fro against her feet.",
  "In the middle of the river Old Sau stopped rowing. They sat and listened, as if the wind were about to speak.",
  "“Your father left this with me.” He handed her a parcel of oiled paper, tied with a strip of brittle bamboo.",
  "Hanh did not open it. She put it beside the letter, the two of them close together in her wet pocket.",
  "Across the bridge the fishing lamps came on one by one. Someone was calling a child home for supper.",
  "Old Sau leaned on his pole. The ferry turned its bow towards the lights, slowly, as if it had long known the way.",
] as const;

const FR_LINES = [
  "Hanh entendit la rame heurter le bord de la barque, au Quai du Vent.",
  "Le vieux Sau attendait au bout du pont, la lanterne à la main.",
] as const;

const EMPTY: DocContent = { type: "doc", content: [{ type: "paragraph" }] };

// Bản tiếng Việt viết tiếp từ đầu của v1, sau lần sửa cuối của v1.
const VI_V2: OriginalVersion = {
  version_id: "5b0f3c1e-2d47-4a61-9c8e-7f1a2b3c4d01",
  version_no: 2,
  label: "Sửa đoạn kết",
  revisions: [
    {
      revisionId: "5b0f3c1e-2d47-4a61-9c8e-7f1a2b3c4d02",
      savedUtcMs: 1796618520000,
    },
  ],
};

const ORIGINAL_ID = "00000000-0000-0000-0000-000000000014" as DocId;

function sampleOriginal(): Original {
  const { docs, doc_versions, doc_revisions } = SAMPLE_WORKSPACE;
  const doc = docs.find(({ doc_id }) => doc_id === ORIGINAL_ID);
  const versions = doc_versions
    .filter(({ doc_id }) => doc_id === ORIGINAL_ID)
    .map(({ version_id, version_no, label }) => ({
      version_id,
      version_no,
      label,
      revisions: doc_revisions
        .filter((revision) => revision.version_id === version_id)
        .map(({ revision_id, saved_utc_ms }) => ({
          revisionId: revision_id,
          savedUtcMs: saved_utc_ms,
        }))
        .sort((a, b) => a.savedUtcMs - b.savedUtcMs),
    }));
  return {
    docId: ORIGINAL_ID,
    title: doc?.title ?? "",
    kicker: "Mùa gió chướng › Chương 12",
    languageTag: doc?.language_tag ?? "vi",
    versions: [...versions, VI_V2],
  };
}

export const ORIGINAL_CONTENT = text("vi-", VI_LINES);

// EN v2 gắn mốc cũ của VI v1 (cần rà), EN v1 gắn đầu của VI v1 (vẫn khớp).
function sampleTranslations(): StoredTranslation[] {
  const { docs, doc_versions, tr_sources } = SAMPLE_WORKSPACE;
  const linked = tr_sources.flatMap((source): StoredTranslation[] => {
    const doc = docs.find(({ doc_id }) => doc_id === source.translated_doc_id);
    const version = doc_versions.find(
      ({ version_id }) => version_id === source.translated_version_id,
    );
    if (!doc || !version || !source.source_revision_id) return [];
    return [
      {
        docId: doc.doc_id,
        versionId: version.version_id,
        versionNo: version.version_no,
        label: version.label,
        title: doc.title,
        languageTag: doc.language_tag,
        content: text("en-", EN_LINES),
        binding: {
          bindingId: source.source_binding_id,
          revisionId: source.source_revision_id,
          reviewed: false,
        },
      },
    ];
  });
  return [
    ...linked.sort((a, b) => b.versionNo - a.versionNo),
    // Mốc nguồn không còn trong kho.
    {
      docId: "5b0f3c1e-2d47-4a61-9c8e-7f1a2b3c4d10" as DocId,
      versionId: "5b0f3c1e-2d47-4a61-9c8e-7f1a2b3c4d11",
      versionNo: 1,
      label: null,
      title: "Le pont du Quai du Vent",
      languageTag: "fr",
      content: text("fr-", FR_LINES),
      binding: {
        bindingId: "5b0f3c1e-2d47-4a61-9c8e-7f1a2b3c4d12",
        revisionId: "5b0f3c1e-2d47-4a61-9c8e-7f1a2b3c4d13",
        reviewed: false,
      },
    },
  ];
}

const DRAFTS: readonly StoredDraft[] = [
  {
    docId: "5b0f3c1e-2d47-4a61-9c8e-7f1a2b3c4d20" as DocId,
    title: "The bridge",
    languageTag: "en",
    content: text("draft-en-", EN_LINES.slice(0, 4)),
  },
  {
    docId: "5b0f3c1e-2d47-4a61-9c8e-7f1a2b3c4d21" as DocId,
    title: "Đoạn kết viết lại",
    languageTag: "vi-VN",
    content: text("draft-vi-", VI_LINES.slice(0, 2)),
  },
];

export function sampleState(linked: boolean): SampleState {
  return {
    original: sampleOriginal(),
    translations: linked ? sampleTranslations() : [],
    drafts: DRAFTS,
  };
}

// So mốc đã gắn với đầu của chính phiên bản chứa mốc đó: có phiên bản mới hơn thì vẫn khớp.
function statusOf(point: SourcePoint | undefined): SourceStatus {
  if (!point) return "source_missing";
  return point.version.revisions.at(-1) === point.revision
    ? "current"
    : "needs_review";
}

function activeSource(original: Original, binding: Binding): ActiveSource {
  const source: ActiveSource = {
    source_binding_id: binding.bindingId,
    reference: {
      revision: { doc_id: original.docId, revision_id: binding.revisionId },
    },
    version: null,
    status: null,
    review: null,
  };
  const point = sourcePoint(original, source);
  return {
    ...source,
    version: point
      ? {
          version_id: point.version.version_id,
          version_no: point.version.version_no,
          label: point.version.label,
        }
      : null,
    status: statusOf(point),
  };
}

export function readComparison(state: SampleState): Comparison {
  return {
    original: state.original,
    translations: state.translations.map((item): TranslationVersion => ({
      docId: item.docId,
      version_id: item.versionId,
      version_no: item.versionNo,
      label: item.label,
      title: item.title,
      languageTag: item.languageTag,
      content: item.content,
      source: activeSource(state.original, item.binding),
      reviewed: item.binding.reviewed,
    })),
    drafts: state.drafts,
  };
}

// Mỗi lần gõ là một mốc mới của bản đang viết. Mốc cuối chưa bản dịch nào dùng thì chỉ dời giờ lưu, để danh
// sách mốc không dài thêm theo từng phím.
export function editOriginal(
  state: SampleState,
  savedUtcMs: number,
): SampleState {
  const { original } = state;
  const version = original.versions.at(-1);
  const tip = version?.revisions.at(-1);
  if (!version || !tip) return state;
  const used = state.translations.some(
    ({ binding }) => binding.revisionId === tip.revisionId,
  );
  const revisions: readonly Revision[] = used
    ? [...version.revisions, { revisionId: crypto.randomUUID(), savedUtcMs }]
    : [...version.revisions.slice(0, -1), { ...tip, savedUtcMs }];
  return {
    ...state,
    original: {
      ...original,
      versions: [...original.versions.slice(0, -1), { ...version, revisions }],
    },
  };
}

function bind(revisionId: string, reviewed: boolean): Binding {
  return { bindingId: crypto.randomUUID(), revisionId, reviewed };
}

function setBinding(
  state: SampleState,
  versionId: string,
  binding: Binding,
): SampleState {
  return {
    ...state,
    translations: state.translations.map((item) =>
      item.versionId === versionId ? { ...item, binding } : item,
    ),
  };
}

export interface Marked {
  readonly state: SampleState;
  // Đặt lại nguồn cũ trên trạng thái lúc hoàn tác; null khi nguồn cũ không còn.
  readonly undo: ((now: SampleState) => SampleState) | null;
}

// «Đánh dấu đã rà»: đổi nguồn sang mốc hiện tại của bản gốc.
export function markReviewed(state: SampleState, versionId: string): Marked {
  const item = state.translations.find((row) => row.versionId === versionId);
  const now = currentPoint(state.original);
  if (!item || !now) return { state, undo: null };
  const previous = item.binding;
  const missing =
    activeSource(state.original, previous).status === "source_missing";
  return {
    state: setBinding(state, versionId, bind(now.revision.revisionId, true)),
    undo: missing ? null : (latest) => setBinding(latest, versionId, previous),
  };
}

export interface Opened {
  readonly state: SampleState;
  readonly versionId: string;
}

function addTranslation(
  state: SampleState,
  draft: StoredDraft,
  revisionId: string,
): Opened {
  const versionId = crypto.randomUUID();
  const item: StoredTranslation = {
    docId: draft.docId,
    versionId,
    versionNo: 1,
    label: null,
    title: draft.title,
    languageTag: draft.languageTag,
    content: draft.content,
    binding: bind(revisionId, false),
  };
  return {
    state: { ...state, translations: [...state.translations, item] },
    versionId,
  };
}

export function createTranslation(
  state: SampleState,
  languageTag: string,
  revisionId: string,
): Opened {
  const draft: StoredDraft = {
    docId: crypto.randomUUID() as string as DocId,
    title: state.original.title,
    languageTag,
    content: EMPTY,
  };
  return addTranslation(state, draft, revisionId);
}

export function linkDraft(
  state: SampleState,
  docId: string,
  revisionId: string,
): Opened | null {
  const draft = state.drafts.find((item) => item.docId === docId);
  if (!draft) return null;
  const drafts = state.drafts.filter((item) => item !== draft);
  return addTranslation({ ...state, drafts }, draft, revisionId);
}
