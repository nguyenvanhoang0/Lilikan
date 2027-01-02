// Bộ lệnh mẫu cho trình duyệt (phiếu P-B10): cùng kiểu `WritingCommands` với lõi thật, dữ liệu khởi đầu từ bộ
// mẫu P-D01 và giữ trong `Storage` của tab (sessionStorage), để tải lại trang vẫn còn Truyện, Chương, chữ đã
// lưu và điểm Viết tiếp. Chỉ dùng khi không chạy trong Tauri; không phải lõi, chỉ giữ đủ hành vi cho luồng viết:
// gửi lại cùng `op_id` trả lại kết quả cũ (MHT-06), lưu sai `expected_rev` trả `conflict.stale`.
// Khi chạy dev, `?sample=empty` dựng kho rỗng và `?sample=error&code=<mã loi.toml>` làm mọi lệnh đọc Thư viện
// trả lỗi (mã ngoài danh mục giữ lỗi mẫu `db.busy`), để kiểm và chụp các trạng thái rỗng, lỗi (P-B03).
// `?timeline=off` tắt Timeline ở mọi Truyện (P-B48).
// `?vault=read-only` mở kho chỉ đọc: `vault_status.read_only` đúng và Doc mở không quyền sửa (P-B57).
// `?vault=first-run` là kho vừa tự tạo ở Documents trong lần mở đầu; ghép với `?sample=empty` (P-E78).
import { sampleImportPreview, SAMPLE_IMPORT_SIZE } from "./sample-import";
import { sampleArchive, type SampleArchiveState } from "./sample-archive";
import { sampleRemoval } from "./sample-removal";
import { sampleIdeas, type SampleUseTarget } from "./sample-ideas";
import {
  sampleTimelines,
  type SampleParagraph,
  seedTimelineBook,
  type SampleChapterDoc,
  type TimelineBook,
} from "./sample-timelines";
import {
  samplePropositions,
  type PropositionBook,
} from "./sample-propositions";
import {
  designTermBook,
  emptyTermBook,
  sampleTerms,
  type TermBook,
} from "./sample-terms";
import type { PubRecordAddManyRes } from "../types/gen/PubRecordAddManyRes";
import { PARAMS } from "../types/gen/params";
import type { CfgLocalTarget } from "../types/gen/CfgLocalTarget";
import type { TlTimeline } from "../types/gen/TlTimeline";
import { foldVi } from "../text/fold-vi";
import type { CoverChange } from "../types/gen/CoverChange";
import type { LibImageImportRes } from "../types/gen/LibImageImportRes";
import type { LibraryImage } from "../types/gen/LibraryImage";
import {
  drawImage,
  imageSampleOptions,
  importedImage,
  listImages,
  seedImages,
  type ImageSampleOptions,
} from "./sample-images";
import type { BackupSample } from "./backup-commands";
import { sampleRegistry } from "./sample-registry";
import {
  backupSampleOptions,
  INITIAL_VAULT,
  sampleBackup,
  type BackupSampleOptions,
  type SampleBackupRun,
} from "./sample-backup";
import type { AppError } from "../types/gen/AppError";
import type { CfgDiagMarkReq } from "../types/gen/CfgDiagMarkReq";
import type { CfgScopeGetRes } from "../types/gen/CfgScopeGetRes";
import type { CfgScopeSetRes } from "../types/gen/CfgScopeSetRes";
import type { Chapter } from "../types/gen/Chapter";
import type { ChapterId } from "../types/gen/ChapterId";
import { MAIN_CHAPTER_KIND } from "./chapter-kind";
import { ERROR_CODE, ERROR_RETRY } from "../types/gen/codes";
import type { CheckDismissal } from "../types/gen/CheckDismissal";
import type { ContextId } from "../types/gen/ContextId";
import type { DocId } from "../types/gen/DocId";
import type { DocTarget } from "../types/gen/DocTarget";
import type { EdDocCreateRes } from "../types/gen/EdDocCreateRes";
import type { FieldError } from "../types/gen/FieldError";
import type { ChapterSplitPoint } from "../types/gen/ChapterSplitPoint";
import type { LibChapterSplitRes } from "../types/gen/LibChapterSplitRes";
import type { LibChapterCreateRes } from "../types/gen/LibChapterCreateRes";
import type { LibDocPlaceGetRes } from "../types/gen/LibDocPlaceGetRes";
import type { LibDraftMoveRes } from "../types/gen/LibDraftMoveRes";
import type { LibChapterMoveRes } from "../types/gen/LibChapterMoveRes";
import type { LibChaptersMoveRes } from "../types/gen/LibChaptersMoveRes";
import type { LibDraftToChapterRes } from "../types/gen/LibDraftToChapterRes";
import type { LibStoryCreateRes } from "../types/gen/LibStoryCreateRes";
import type { RecentDoc } from "../types/gen/RecentDoc";
import type { ResumePoint } from "../types/gen/ResumePoint";
import type { JsonValue } from "../types/gen/serde_json/JsonValue";
import type { ScopeTarget } from "../types/gen/ScopeTarget";
import type { ShelfStory } from "../types/gen/ShelfStory";
import type { Story } from "../types/gen/Story";
import type { StoryId } from "../types/gen/StoryId";
import type { ToolsTarget } from "../types/gen/ToolsTarget";
import type { LibVolumeCreateRes } from "../types/gen/LibVolumeCreateRes";
import type { LibVolumeDeleteRes } from "../types/gen/LibVolumeDeleteRes";
import type { LibVolumeMoveRes } from "../types/gen/LibVolumeMoveRes";
import type { ArchiveAttached } from "../types/gen/ArchiveAttached";
import type { VaultArchivePreviewRes } from "../types/gen/VaultArchivePreviewRes";
import type { Volume } from "../types/gen/Volume";
import type { VolumeId } from "../types/gen/VolumeId";
import type { LibReviewItem } from "../types/gen/LibReviewItem";
import { reviewPage } from "./sample-review";
import type { VersionBook } from "../features/versions/version-book";
import {
  compareSample,
  createSampleVersion,
  labelSplit,
  latestMainSave,
  listVersions,
  restoreSample,
  sampleRevision,
  savedContent,
  saveVersion,
  renameSampleVersion,
  setSampleMain,
  setSampleWorking,
  undoSampleVersion,
  versionTip,
  publishableRevisions,
} from "./sample-versions";
import {
  blockedChapters,
  chapterTargets,
  newerStages,
  undoBatch,
  wrongBatchField,
} from "./sample-stage-batch";
import {
  confirmMark,
  marksOf,
  workingStage,
  SAMPLE_KINDS,
  sampleNumbers,
  sampleRecordedNumber,
  sampleStamp,
  undoMark,
  nextVolume,
  placedBefore,
  toldAfterVolumeMove,
  ungathered,
  volumeAfterGroup,
  type MovedChapter,
  type SampleGather,
  type SampleMark,
} from "./sample-structure";
import {
  NO_COUNTS,
  samePoint,
  splitContent,
  type SampleSplit,
} from "./sample-split";
import { countWords } from "../editor/word-count";
import { firstLine } from "../text/first-line";
import { placeIndex, volumeOrderPlace } from "../workspace/chapter-place";
import { DEFAULT_SHELF_PAGE_SIZE } from "../workspace/shelf-pages";
import { SAMPLE_WORKSPACE } from "../samples/workspace";
import type { WikiCitationListRes } from "../types/gen/WikiCitationListRes";
import type { WikiProfileGetRes } from "../types/gen/WikiProfileGetRes";
import { emptyTools, sampleTools, type SampleToolsState } from "./sample-tools";
import {
  emptyStorySettings,
  refusedField,
  sampleStorySettings,
  type SampleStorySettings,
} from "./sample-story-settings";
import { FIRST_CHAPTER_KEY } from "./story-settings";
import { sampleWiki, type SampleWikiShare } from "./sample-wiki";
import type { SampleRename, SampleTextPlace } from "./sample-wiki-rename";
import type { SampleFieldBook } from "./sample-wiki-fields";
import type { SampleWikiMerge, SampleWikiUses } from "./sample-wiki-merge";
import type { SampleTakeOver } from "./sample-wiki-take-over";
import type { VaultLastTarget } from "../types/gen/VaultLastTarget";
import type { JourGoal } from "../types/gen/JourGoal";
import type { JourMilestone } from "../types/gen/JourMilestone";
import type { JourNote } from "../types/gen/JourNote";
import type { JourOutputScope } from "../types/gen/JourOutputScope";
import { newOpId, type WritingCommands } from "./commands";

type ErrorCode = keyof typeof ERROR_CODE;

// Lỗi mẫu mặc định có `retry`, để trạng thái lỗi hiện cả nút Thử lại.
const SAMPLE_LOAD_ERROR_CODE: ErrorCode = "db.busy";
const STORAGE_KEY = "lilikan.sample";
const SAMPLE_VAULT_ID = "0198f1a2-7c00-7000-8000-000000000078";
const OTHER_VAULT_ID = "00000000-0000-4000-8000-0000000000e9";
const FIRST_RUN_VAULT = "C:\\Users\\Hạnh\\Documents\\Lilikan";
// `[thu_vien] ten_toi_da` như lõi, đếm Unicode scalar.
const TITLE_LIMIT = 200;
const TITLE_COLLATOR = new Intl.Collator("vi");

interface SampleStory {
  story: Story;
  context_id: ContextId;
  volumes: Volume[];
  genre: string | null;
  word_count: number | null;
}

interface SampleChapter extends MovedChapter {
  story_id: StoryId;
  archived?: boolean;
  // Số mục đi kèm khi lưu trữ (phiếu P-E33).
  attached?: ArchiveAttached;
}

interface SampleDoc {
  context_id: ContextId;
  version_id: string;
  revision_id: string;
  content: JsonValue;
  // Phiên bản và mốc, có từ lần lưu đầu (phiếu P-E25).
  versions?: VersionBook;
  title?: string;
  // Có ở Bản thảo: Quyển đang chứa, `null` là đặt thẳng trong Truyện hoặc Thư viện (P-B59).
  draft?: { volume_id: VolumeId | null };
  updated_utc_ms?: number;
  archived?: boolean;
  // Bản mẫu cũ chưa biết lịch sử nên chỉ mở lại khi cờ này xác nhận còn trống.
  blank_history?: boolean;
}

import type { OpId } from "../types/gen/OpId";
import type { PubStoryProgressGetRes } from "../types/gen/PubStoryProgressGetRes";
import type { StorySave } from "../types/gen/StorySave";
type PublicationState = Pick<
  PubStoryProgressGetRes,
  "records" | "targets" | "readiness" | "untargeted"
> & {
  // Mốc cuối mỗi buổi theo Chương, bộ thử đặt sẵn (phiếu P-F57).
  saves?: Record<string, StorySave[]>;
  // Lần đã bỏ, để bỏ lại lần nữa không thành lỗi.
  voided?: string[];
  // Các lần đăng của mỗi lượt ghi nhiều Chương, theo mã lượt.
  batches?: Record<string, string[]>;
};
// Mục tiêu kèm các đoạn chỉ tiêu theo ngày bắt đầu, như `journey_goal_periods`; đoạn sau thay đoạn trước từ ngày của nó.
type SampleGoal = JourGoal & {
  segments?: { start_day: string; target: number; paused: boolean }[];
};

interface SampleState {
  // Điều đã bỏ qua ở cột Kiểm tra, kèm ngữ cảnh chứa nó (phiếu P-E27).
  checkDismissals?: { context_id: ContextId; item: CheckDismissal }[];
  timelines?: TlTimeline[];
  timelineBook?: TimelineBook;
  propositions?: PropositionBook;
  marks?: SampleMark[];
  gathers?: Record<string, SampleGather>;
  termBook?: TermBook;
  goals?: SampleGoal[];
  goalPins?: string[];
  wiki?: WikiProfileGetRes[];
  wikiShares?: SampleWikiShare[];
  wikiFields?: Record<string, SampleFieldBook>;
  // Nguồn theo ID hồ sơ (P-K20).
  wikiSources?: Record<string, WikiCitationListRes>;
  wikiUses?: SampleWikiUses;
  wikiMerges?: SampleWikiMerge[];
  wikiTakeOvers?: SampleTakeOver[];
  wikiTextPlaces?: SampleTextPlace[];
  wikiRenames?: Record<string, SampleRename>;
  reviews?: LibReviewItem[];
  // Quyển còn hồ sơ, ý tưởng hay cảnh dự kiến của mô-đun, nên không phải Quyển trống (phiếu P-A96).
  module_volumes?: VolumeId[];
  // Trống ở bản mẫu đã lưu trước P-E20.
  archive?: SampleArchiveState;
  // Quyển trống đã xóa hẳn theo `op_id` của lượt xóa (phiếu P-E33).
  deletedVolumes?: Record<
    string,
    { story_id: StoryId; volume: Volume; index: number }
  >;
  milestones?: JourMilestone[];
  // Ghi chú theo phiên và số đã cấp; xóa ghi chú không cấp lại số (phiếu P-F49).
  sessionNotes?: Record<string, { last: number; notes: JourNote[] }>;
  // Trống ở bản mẫu đã lưu trước P-E04.
  tools?: SampleToolsState;
  pins?: string[];
  publications?: Record<string, PublicationState>;
  stories: SampleStory[];
  chapters: SampleChapter[];
  // Các lượt chia Chương còn hoàn tác được (P-A99).
  splits?: Record<string, SampleSplit>;
  // Trống ở bản mẫu đã lưu trước P-B58.
  images?: LibraryImage[];
  docs: Record<string, SampleDoc>;
  // Điểm Viết tiếp theo Doc (khóa `context_id/doc_id`) và điểm của không gian `main`.
  doc_points: Record<string, ResumePoint>;
  space_point: ResumePoint | null;
  // Mở gần nhất ở khung chính, mới trước. Trống ở bản mẫu đã lưu trước P-B96.
  recent?: RecentDoc[];
  // Bố cục Soạn thảo theo mã kho (P-E68). Trống khi chưa ghi lần nào.
  layouts?: Record<string, string>;
  // Kết quả theo `op_id` của mutation đã chạy, trả lại khi gửi lại.
  ops: Record<string, unknown>;
  // Trống ở bản mẫu đã lưu trước P-G69.
  storySettings?: SampleStorySettings;
  // Mốc chẩn đoán đã nhận, để bộ thử đọc lại như dòng trong `diagnostics.sqlite3`.
  diagnostics: CfgDiagMarkReq[];
}

export interface SampleOptions {
  readonly empty: boolean;
  readonly backup?: BackupSampleOptions;
  readonly images?: ImageSampleOptions;
  readonly failLibraryWith: ErrorCode | null;
  readonly exportConflict?: boolean;
  readonly readOnly?: boolean;
  readonly firstRun?: boolean;
  readonly timelineOff?: boolean;
  // Như trên, và bộ đọc tính năng cũng báo đang tắt (phiếu P-E42).
  readonly timelineHidden?: boolean;
  // Tính năng Mệnh đề đang tắt.
  readonly propositionsOff?: boolean;
  // `idea.quick` tắt (phiếu P-E29).
  readonly ideasOff?: boolean;
  // Số Chương có số của Truyện đầu, khi cần nhiều hơn bộ mẫu.
  readonly chapters?: number;
  // Đối chiếu bản dịch ở mức Nâng cao (`lang.term`); "design" kèm bảng thuật ngữ của A28 (P-E12).
  readonly terms?: "on" | "design";
  readonly wikiOff?: boolean;
  // Mã bản dựng (phiếu P-F70); thiếu là bản dựng trên máy người làm.
  readonly commit?: string;
  readonly failures?: boolean;
}

function appError(code: ErrorCode, detail: string | null = null): AppError {
  return {
    code: ERROR_CODE[code],
    retry: ERROR_RETRY[code],
    detail,
    fields: null,
  };
}

// Từ chối như lõi: bên gọi nhận đúng `AppError`, `attempt`/`libraryRead` đổi thành Promise bị từ chối.
export function fail(code: ErrorCode, detail?: string): never {
  // eslint-disable-next-line @typescript-eslint/only-throw-error -- Lệnh mẫu từ chối bằng AppError như bridge.
  throw appError(code, detail);
}

// Từ chối nêu từng đối tượng vướng; danh sách trống thì đi tiếp.
function failFields(fields: FieldError[]): void {
  if (fields.length === 0) return;
  // eslint-disable-next-line @typescript-eslint/only-throw-error -- Lệnh mẫu từ chối bằng AppError như bridge.
  throw { ...appError("conflict.state"), fields } satisfies AppError;
}

// Tên như `checked_title` của lõi: từ chối ký tự điều khiển và tên quá dài, rồi bỏ khoảng trắng hai đầu.
function checkedTitle(raw: string): string {
  const title = raw.replace(/^\p{White_Space}+|\p{White_Space}+$/gu, "");
  if (
    /[\p{Cc}\u2028\u2029]/u.test(raw) ||
    Array.from(title).length > TITLE_LIMIT
  )
    failField("title");
  return title;
}

function failField(
  field: string,
  code: ErrorCode = "input.invalid",
  reason_key = "invalid",
): never {
  // eslint-disable-next-line @typescript-eslint/only-throw-error -- Lệnh mẫu từ chối bằng AppError như bridge.
  throw {
    ...appError(code),
    fields: [{ field, reason_key }],
  } satisfies AppError;
}

function rejectWith(error: AppError): Promise<never> {
  // eslint-disable-next-line @typescript-eslint/prefer-promise-reject-errors -- Bridge IPC trả lỗi theo AppError.
  return Promise.reject(error);
}

// Chương như lõi trả, bỏ khóa Truyện chỉ dùng để lọc trong bản mẫu.
function toChapter(chapter: SampleChapter): Chapter {
  return {
    chapter_id: chapter.chapter_id,
    volume_id: chapter.volume_id,
    title: chapter.title,
    kind_id: chapter.kind_id,
    position_no: chapter.position_no,
    chapter_no: chapter.chapter_no,
    sort_key: chapter.sort_key,
    doc_id: chapter.doc_id,
  };
}

function targetKey(target: DocTarget): string {
  return `${target.context_id}/${target.doc_id}`;
}

function sortKey(position: number): string {
  return String(position).padStart(8, "0");
}

function isDocumentNode(
  value: JsonValue | undefined,
): value is Record<string, JsonValue> {
  return typeof value === "object" && value !== null && !Array.isArray(value);
}

function blankDocument(doc: JsonValue): boolean {
  return (
    isDocumentNode(doc) &&
    doc.type === "doc" &&
    Array.isArray(doc.content) &&
    doc.content.every(
      (paragraph) =>
        isDocumentNode(paragraph) &&
        paragraph.type === "paragraph" &&
        (paragraph.content === undefined ||
          (Array.isArray(paragraph.content) &&
            paragraph.content.every(
              (node) =>
                isDocumentNode(node) &&
                (node.type === "hardBreak" ||
                  (node.type === "text" &&
                    typeof node.text === "string" &&
                    /^\p{White_Space}*$/u.test(node.text))),
            ))),
    )
  );
}

// Dữ liệu khởi đầu từ bộ mẫu P-D01, chỉ giữ trường mà lõi trả (B05-Q6); chưa có thì để trống.
function seedState(empty: boolean, chapterCount = 0): SampleState {
  const workspace = SAMPLE_WORKSPACE;
  const stories: SampleStory[] = empty
    ? []
    : workspace.stories.map((story) => ({
        story: {
          story_id: story.story_id,
          title: story.title,
          description: story.description,
          cover_asset_id: story.cover_asset_id,
          created_utc_ms: 0,
          updated_utc_ms: 0,
        },
        context_id: story.context_id,
        volumes: workspace.volumes
          .filter((volume) => volume.story_id === story.story_id)
          .map((volume) => ({
            volume_id: volume.volume_id,
            title: volume.title,
            cover_asset_id: null,
          })),
        genre: story.genre,
        word_count: story.word_count,
      }));
  const chapters: SampleChapter[] = empty
    ? []
    : workspace.chapters.map((chapter) => ({
        chapter_id: chapter.chapter_id,
        story_id: chapter.story_id,
        volume_id: chapter.volume_id,
        title: chapter.title,
        kind_id: MAIN_CHAPTER_KIND,
        position_no: chapter.position_no,
        chapter_no: chapter.chapter_no,
        sort_key: sortKey(chapter.position_no),
        doc_id: chapter.doc_id,
      }));
  const last = chapters.at(-1);
  for (let no = chapters.length; last && no <= chapterCount; no += 1) {
    chapters.push({
      ...last,
      chapter_id: `sample-chapter-${no}` as ChapterId,
      title: `Chương mẫu ${no}`,
      position_no: no + 1,
      chapter_no: no,
      sort_key: sortKey(no + 1),
      doc_id: null,
    });
  }
  const docs: Record<string, SampleDoc> = {};
  if (!empty) {
    for (const doc of workspace.docs) {
      docs[doc.doc_id] = {
        context_id: doc.context_id,
        version_id: doc.resume_point?.version_id ?? doc.rev,
        revision_id: doc.rev,
        content: doc.content,
        title: doc.title,
        draft:
          doc.context_id === workspace.library_context_id
            ? { volume_id: null }
            : undefined,
        updated_utc_ms: Date.now(),
        blank_history: blankDocument(doc.content),
      };
    }
  }
  return {
    stories,
    chapters,
    docs,
    doc_points: {},
    space_point: null,
    ops: {},
    diagnostics: [],
  };
}

// Đoạn và tiêu đề của bài, đếm như lõi.
function paragraphsOf(content: JsonValue): SampleParagraph[] {
  interface Block {
    type?: string;
    text?: string;
    attrs?: { id?: string };
    content?: Block[];
  }
  const textOf = (block: Block): string =>
    block.text ?? (block.content ?? []).map(textOf).join("");
  const read = (block: Block): SampleParagraph[] =>
    block.type === "paragraph" || block.type === "heading"
      ? [{ id: block.attrs?.id ?? "", text: textOf(block) }]
      : (block.content ?? []).flatMap(read);
  return read(content as Block);
}

export function sampleOptionsFor(search: string): SampleOptions {
  if (!import.meta.env.DEV) return { empty: false, failLibraryWith: null };
  const params = new URLSearchParams(search);
  const code = params.get("code");
  return {
    empty: params.get("sample") === "empty",
    backup: backupSampleOptions(params),
    images: imageSampleOptions(params),
    exportConflict: params.get("export-conflict") === "1",
    readOnly: params.get("vault") === "read-only",
    firstRun: params.get("vault") === "first-run",
    timelineOff: ["off", "hidden"].includes(params.get("timeline") ?? ""),
    timelineHidden: params.get("timeline") === "hidden",
    propositionsOff: params.get("propositions") === "off",
    ideasOff: params.get("ideas") === "off",
    chapters: Number(params.get("chapters") ?? 0),
    terms:
      params.get("terms") === "design"
        ? "design"
        : params.has("terms")
          ? "on"
          : undefined,
    wikiOff: params.get("wiki") === "off",
    commit: params.get("commit") ?? undefined,
    failures: params.get("failures") === "1",
    failLibraryWith:
      params.get("sample") === "error"
        ? code !== null && Object.hasOwn(ERROR_CODE, code)
          ? (code as ErrorCode)
          : SAMPLE_LOAD_ERROR_CODE
        : null,
  };
}

// Chỉ khi chạy dev: bộ thử đặt `globalThis.lilikanSample` để giữ lệnh (IPC chậm) hoặc trả lỗi trước khi lệnh
// chạy (lỗi có thể thử lại), và đọc thứ tự gửi. P-B19 đếm riêng theo tên lệnh, gồm cả lượt gửi lại.
// Mỗi lỗi đặt trước khớp một lần gọi rồi bị gỡ. Không có móc này thì lệnh chạy như thường.
interface SampleFault {
  readonly command: string;
  readonly callNumber?: number;
  // Trường của yêu cầu phải khớp (so bằng JSON), ví dụ `{ save_kind: "session_end" }`.
  readonly match?: Record<string, unknown>;
  readonly code?: ErrorCode;
  readonly hold?: boolean;
  readonly after?: boolean;
  readonly reasonKey?: string;
  readonly fields?: FieldError[];
  readonly detail?: string;
  readonly receipt?: JsonValue | null;
  // Trường của kết quả bị đổi, để giả dữ liệu do nơi khác vừa sửa.
  readonly patch?: Record<string, unknown>;
  // Kết quả thay hẳn, không chạy lệnh, cho dữ liệu mà cầu mẫu không có.
  readonly replace?: JsonValue;
}

interface SampleCallKey {
  readonly command: string;
  readonly callNumber: number;
}

interface SampleCall extends SampleCallKey {
  readonly req: unknown;
  done: boolean;
}

type SampleRelease = (() => void) & SampleCallKey;

interface SampleHook {
  readonly faults: SampleFault[];
  // Ca cũ thả theo hàng đợi. Ca mới chọn hàm thả bằng tên lệnh và lần gọi.
  readonly held: SampleRelease[];
  readonly calls: SampleCall[];
  callCounts?: Map<string, number>;
  // Kết thúc một lượt sao lưu tự động (phiếu P-E94).
  settleBackup?: (run: SampleBackupRun) => void;
  loseVaultFolder?: () => void;
  // Ngôn ngữ của từng Doc; Doc vắng ở đây là tiếng Việt (phiếu P-F79).
  readonly languages?: Readonly<Record<string, string>>;
}

function sampleHook(): SampleHook | null {
  if (!import.meta.env.DEV) return null;
  return (globalThis as { lilikanSample?: SampleHook }).lilikanSample ?? null;
}

function matches(req: unknown, match: Record<string, unknown> | undefined) {
  if (match === undefined) return true;
  const fields = req as Record<string, unknown>;
  return Object.entries(match).every(
    ([key, value]) => JSON.stringify(fields[key]) === JSON.stringify(value),
  );
}

async function viaHook(
  command: string,
  req: unknown,
  run: (req: unknown) => Promise<unknown>,
): Promise<unknown> {
  const hook = sampleHook();
  if (hook === null) return run(req);
  const counts = (hook.callCounts ??= new Map<string, number>());
  const callNumber = (counts.get(command) ?? 0) + 1;
  counts.set(command, callNumber);
  const call = { command, callNumber, req, done: false };
  hook.calls.push(call);
  const index = hook.faults.findIndex(
    (fault) =>
      fault.command === command &&
      (fault.callNumber === undefined || fault.callNumber === callNumber) &&
      matches(req, fault.match),
  );
  const fault = index < 0 ? null : (hook.faults.splice(index, 1)[0] ?? null);
  // Giữ sau khi ghi để thử mất phản hồi, không chặn lượt gửi lại cùng op_id.
  const hold = () =>
    new Promise<void>((resolve) => {
      hook.held.push(Object.assign(resolve, { command, callNumber }));
    });
  if (fault?.hold && !fault.after) await hold();
  try {
    if (fault?.replace !== undefined) return fault.replace;
    if (fault?.code === undefined) {
      const result = await run(req);
      if (fault?.hold && fault.after) await hold();
      if (fault?.patch !== undefined)
        return { ...(result as object), ...fault.patch };
      if (
        fault?.receipt !== undefined &&
        result !== null &&
        typeof result === "object" &&
        "receipt" in result
      ) {
        return { ...result, receipt: fault.receipt };
      }
      return result;
    }
    if (fault.after) {
      await run(req);
      if (fault.hold) await hold();
    }
    const error = appError(fault.code);
    if (fault.detail !== undefined) error.detail = fault.detail;
    if (fault.fields !== undefined) error.fields = fault.fields;
    else if (fault.reasonKey !== undefined)
      error.fields = [{ field: "destination", reason_key: fault.reasonKey }];
    return await rejectWith(error);
  } finally {
    call.done = true;
  }
}

// Bản mẫu dev chỉ ghép tiêu đề và chữ thô từ các khối để minh họa (không chuyển đổi Markdown).
function sampleText(content: JsonValue): string {
  if (typeof content !== "object" || content === null || Array.isArray(content))
    return "";
  const blocks = content.content;
  if (!Array.isArray(blocks)) return "";
  return blocks
    .map((block) => {
      if (typeof block !== "object" || block === null || Array.isArray(block))
        return "";
      if (block.type === "sceneBreak") return "* * *";
      const children = block.content;
      if (!Array.isArray(children)) return "";
      return children
        .map((node) => {
          if (typeof node !== "object" || node === null || Array.isArray(node))
            return "";
          if (node.type === "hardBreak") return "\n";
          return typeof node.text === "string" ? node.text : "";
        })
        .join("");
    })
    .join("\n\n");
}

function sampleExportFileName(title: string, position: number): string {
  const cleaned = Array.from(title)
    .filter((ch) => {
      const code = ch.charCodeAt(0);
      return code >= 0x20 && code !== 0x7f && !'\\/:*?"<>|'.includes(ch);
    })
    .join("")
    .trimStart()
    .replace(/[.\s]+$/u, "");
  const stem = (cleaned || "Chương").slice(0, 60).replace(/[.\s]+$/u, "");
  return `${String(position).padStart(3, "0")}-${stem || "Chương"}.md`;
}

const SAMPLE_EXPORT_BATCH = 10;
const SAMPLE_PACKAGE_BYTES = 4_404_019;

function samplePackageName(title: string): string {
  const day = new Date().toLocaleDateString("sv-SE");
  const stem = title.replace(/[\\/:*?"<>|]/gu, "").trim();
  return `${stem || "Chưa đặt tên"} · ${day}.lilikan`;
}

interface SampleExportJob {
  phase: "queued" | "running" | "done" | "failed" | "cancelled";
  item_count: number;
  receipt: JsonValue | null;
  error: AppError | null;
  polls: number;
  conflict: boolean;
  // Biên nhận khi xong; việc không phải việc xuất thì không mở được nơi lưu.
  doneReceipt: JsonValue | null;
  exports: boolean;
  // Tệp gói chỉ có thật khi việc xong.
  packagePath: string | null;
  fileNames: string[];
}

// Mặc định của danh mục cho thiết lập soạn thảo (P-E57); lõi thật so cùng tệp mẫu `app/tests/fixtures/p-e57`.
const CATALOG_DEFAULTS: Readonly<Record<string, string | number | boolean>> = {
  "ed.font": "serif",
  "ed.font_size": "medium",
  "ed.spellcheck": "off",
  "ed.auto_pair": true,
  "ed.quote_style": "curly",
  "ed.chapter_length": 2000,
  "journal.active_gap_min": 3,
};

export function sampleCommands(
  storage: Storage,
  options: SampleOptions,
): WritingCommands & {
  backup: BackupSample;
  pickExportFolder: () => Promise<string | null>;
} {
  const stored = storage.getItem(STORAGE_KEY);
  const state: SampleState =
    stored === null
      ? seedState(options.empty, options.chapters)
      : (JSON.parse(stored) as SampleState);

  const terms = sampleTerms({
    book: () =>
      (state.termBook ??=
        options.terms === "design" ? designTermBook() : emptyTermBook()),
    persist,
    read: libraryRead,
    stories: () => state.stories.map(({ story }) => story),
    enabled: options.terms !== undefined,
    wikiOff: options.wikiOff === true,
    readOnly: options.readOnly === true,
    fail,
  });
  const wiki = sampleWiki({
    state,
    empty: options.empty,
    wikiOff: options.wikiOff === true,
    stories: () => state.stories.map(({ story }) => story),
    bodyText: (target) =>
      paragraphsOf(findDoc(target).content).map(({ text }) => text),
    textDocs: {
      place(target) {
        const doc = state.docs[target.doc_id];
        if (!doc || doc.context_id !== target.context_id) return null;
        const home = docPlace(target);
        const chapter = state.chapters.find(
          ({ doc_id }) => doc_id === target.doc_id,
        );
        const main = versionTip(doc, null);
        return {
          context_id: target.context_id,
          doc_id: target.doc_id,
          story_id: home.story_id ?? fail("notfound.object"),
          story_title: home.story_title ?? "",
          volume_title: home.volume_title,
          chapter_id: chapter?.chapter_id ?? null,
          chapter_no: chapter?.chapter_no ?? null,
          title: home.title,
          archived: (chapter?.archived ?? doc.archived) === true,
          main_text:
            main.version_id === doc.version_id
              ? null
              : sampleText(main.content),
        };
      },
      order: ({ doc_id }) =>
        state.chapters.find((chapter) => chapter.doc_id === doc_id)
          ?.position_no ?? Infinity,
      read: (target) => findDoc(target),
      write(target, content) {
        const doc = findDoc(target);
        const revision_id = saveVersion(
          doc,
          { expected_rev: doc.revision_id, content, session_end: false },
          fail,
        );
        doc.updated_utc_ms = Date.now();
        return revision_id;
      },
    },
    read: libraryRead,
    write: writeOnce,
    fail,
  });
  // Truyện chứa Quyển; `null` là Thư viện. Truyện, Quyển không có thì từ chối.
  function storyOf(target: ToolsTarget | ScopeTarget): StoryId | null {
    if (target.kind === "library") return null;
    const owner = state.stories.find(({ story, volumes }) =>
      target.kind === "story"
        ? story.story_id === target.id
        : volumes.some(({ volume_id }) => volume_id === target.id),
    );
    return (owner ?? fail("notfound.object")).story.story_id;
  }
  const tools = sampleTools({
    state: (state.tools ??= emptyTools()),
    persist,
    readOnly: options.readOnly === true,
    fail,
    storyOf,
    volumesOf: (story) =>
      findStory(story).volumes.map(({ volume_id }) => volume_id),
  });
  const settings = sampleStorySettings(
    (state.storySettings ??= emptyStorySettings()),
    (key) =>
      JSON.parse(storage.getItem(settingKey(key)) ?? "null") as JsonValue,
  );
  // Cầu mẫu mở sẵn mục tiêu, tiến độ (và thuật ngữ khi `?terms`) để các màn đó xem được ngay. Truyện đã chỉnh ở
  // Bộ công cụ thì theo đúng Bộ công cụ.
  const opened = [
    "jour.goal",
    "lib.pub",
    ...(options.propositionsOff === true ? [] : ["wiki.prop"]),
    ...(options.terms === undefined ? [] : ["lang.term"]),
  ];
  const images = (state.images ??= seedImages(options.images?.count ?? 0));

  // Bìa phải là ảnh có trong kho, như ràng buộc ở lõi.
  function changeCover(
    target: { cover_asset_id: string | null },
    cover: CoverChange | undefined,
  ): void {
    if (cover === undefined) return;
    const assetId = cover === "clear" ? null : cover.set.asset_id;
    if (assetId !== null && !images.some((item) => item.asset_id === assetId))
      failField("cover");
    target.cover_asset_id = assetId;
  }

  function persist(): void {
    storage.setItem(STORAGE_KEY, JSON.stringify(state));
  }

  // Lượt đã ghi trả đúng kết quả cũ. Lượt mở lại chạy lại phép kiểm vì không ghi gì.
  function once<T>(
    opId: string,
    run: () => T,
    reopen?: () => T | undefined,
  ): Promise<T> {
    if (Object.hasOwn(state.ops, opId)) {
      return Promise.resolve(structuredClone(state.ops[opId] as T));
    }
    const existing = reopen?.();
    if (existing !== undefined) return Promise.resolve(existing);
    const result = run();
    state.ops[opId] = result;
    persist();
    return Promise.resolve(structuredClone(result));
  }

  // Lượt ghi bị từ chối trả lỗi qua Promise, không để lại dấu nhận.
  function versionWrite<T>(opId: string, run: () => T): Promise<T> {
    if (Object.hasOwn(state.ops, opId)) return once(opId, run);
    return attempt(run).then((res) => once(opId, () => res));
  }

  function libraryRead<T>(read: () => T): Promise<T> {
    if (options.failLibraryWith !== null) {
      return rejectWith(appError(options.failLibraryWith));
    }
    try {
      return Promise.resolve(structuredClone(read()));
    } catch (error) {
      return rejectWith(error as AppError);
    }
  }

  // Kiểm quyền ghi trước, rồi mới xét lượt gửi lại như lõi.
  function writeOnce<T>(opId: string, run: () => T): Promise<T> {
    return attempt(() => {
      if (options.readOnly) fail("vault.read_only");
    }).then(() => once(opId, run));
  }

  function findStory(storyId: StoryId): SampleStory {
    const found = state.stories.find((item) => item.story.story_id === storyId);
    if (!found) fail("notfound.object");
    return found;
  }

  function docOf(chapterId: ChapterId) {
    const id = state.chapters.find((c) => c.chapter_id === chapterId)?.doc_id;
    return id ? state.docs[id] : undefined;
  }

  // Bản lưu của bản chính mà nhãn của Chương gắn vào, trống khi bản chính chưa có chữ.
  function labelledSave(doc: SampleDoc | undefined) {
    const save = doc && latestMainSave(doc);
    return save && !blankDocument(savedContent(doc, save.revision_id) ?? null)
      ? save
      : undefined;
  }

  // Chương theo cách nhìn của lượt đặt nhãn. Ngữ cảnh lạ thì từ chối.
  function batchChapter(contextId: ContextId) {
    const story = state.stories.find((s) => s.context_id === contextId);
    if (!story) return fail("notfound.object");
    return (id: ChapterId) => {
      const chapter = chaptersOf(story.story.story_id).find(
        (item) => item.chapter_id === id,
      );
      return (
        chapter && {
          title: chapter.title,
          archived: chapter.archived === true,
          written: labelledSave(docOf(id)) !== undefined,
        }
      );
    };
  }

  function chaptersOf(storyId: StoryId): SampleChapter[] {
    return state.chapters
      .filter((item) => item.story_id === storyId)
      .sort((a, b) => a.sort_key.localeCompare(b.sort_key));
  }

  const keptChapters = (storyId: StoryId) =>
    chaptersOf(storyId).filter(({ archived }) => archived !== true);

  // Doc của Truyện viết sau cùng, cùng mốc thì Chương trước bản thảo; vắng khi Truyện chưa có bài nào.
  function lastWrite({ story, context_id }: SampleStory) {
    const chapters = keptChapters(story.story_id);
    const chapterOf = (id: string) =>
      chapters.find(({ doc_id }) => doc_id === id);
    const [last] = Object.entries(state.docs)
      .filter(
        ([id, doc]) =>
          doc.context_id === context_id &&
          doc.archived !== true &&
          doc.blank_history !== true &&
          doc.updated_utc_ms !== undefined &&
          (doc.draft !== undefined || chapterOf(id) !== undefined),
      )
      .map(([id, doc]) => ({
        id,
        utc_ms: doc.updated_utc_ms ?? 0,
        chapter: chapterOf(id),
      }))
      .sort(
        (left, right) =>
          right.utc_ms - left.utc_ms ||
          Number(!left.chapter) - Number(!right.chapter) ||
          left.id.localeCompare(right.id),
      );
    return last;
  }

  // Truyện trên Kệ: mục ở Lưu trữ không đếm.
  function shelfStory(item: SampleStory): ShelfStory {
    const { story, volumes } = item;
    const chapters = keptChapters(story.story_id);
    const last = lastWrite(item);
    return {
      ...story,
      context_id: item.context_id,
      volume_count: volumes.length,
      chapter_count: chapters.length,
      last_edited: {
        utc_ms: last?.utc_ms ?? story.updated_utc_ms,
        chapter: last?.chapter
          ? { chapter_no: last.chapter.chapter_no, title: last.chapter.title }
          : null,
      },
    };
  }

  // Ghi thứ tự kể mới của cả Truyện và đánh số lại.
  function placeChapters(storyId: StoryId, inStory: SampleChapter[]): void {
    const numbers = sampleNumbers(inStory, settings.firstNumber(storyId));
    inStory.forEach((item, index) => {
      item.position_no = index + 1;
      item.sort_key = sortKey(index + 1);
      item.chapter_no = numbers[index] ?? null;
    });
    state.chapters = [
      ...state.chapters.filter((item) => item.story_id !== storyId),
      ...inStory,
    ];
  }

  // Cả Truyện theo thứ tự kể, gồm bản có dấu của Chương ở Lưu trữ (nằm ngoài `state.chapters`) tại chỗ nó sẽ về.
  // Chương cất sau đặt trước, vì thứ tự ghi lúc cất nó không còn Chương đã cất từ trước.
  function withArchived(storyId: StoryId): SampleChapter[] {
    return Object.values(archive.removed ?? {})
      .filter((back) => back.story_id === storyId)
      .reverse()
      .reduce((all, { order, chapters }) => {
        const hidden = chapters.map((item) => ({ ...item, archived: true }));
        return ungathered([...all, ...hidden], {
          order,
          from: hidden,
          created: null,
          placed: null,
        });
      }, chaptersOf(storyId));
  }

  // Mọi Chương ở Lưu trữ lấy thứ tự mới làm chỗ sẽ về; Chương trong `ids` đi theo Quyển nên mang mã lượt.
  function keepArchivedOrder(
    storyId: StoryId,
    told: readonly SampleChapter[],
    ids: readonly ChapterId[],
    opId: string,
  ): void {
    for (const back of Object.values(archive.removed ?? {})) {
      if (back.story_id !== storyId) continue;
      back.order = told.map((item) => item.chapter_id);
      for (const chapter of back.chapters)
        if (ids.includes(chapter.chapter_id))
          (chapter as SampleChapter).moved_by = opId;
    }
  }

  // Vị trí Chương mới ở cuối một Quyển, kể cả Quyển trống, như `volume_end` của lõi. Chương ở Lưu trữ giữ chỗ
  // trong `inStory` nhưng không làm mốc.
  function volumeEnd(
    volumes: readonly Volume[],
    inStory: readonly SampleChapter[],
    volumeId: VolumeId,
  ): number {
    const kept = inStory.filter(({ archived }) => archived !== true);
    return placeIndex(inStory, volumeOrderPlace(volumes, kept, [], volumeId));
  }

  function findDoc(target: DocTarget): SampleDoc {
    const doc = state.docs[target.doc_id];
    if (!doc || doc.context_id !== target.context_id) {
      fail("notfound.object");
    }
    return doc;
  }

  // Chương và hai nửa của bài ở chỗ chia, từ chối như `read_ground` của lõi.
  function splitGround(point: ChapterSplitPoint) {
    const doc = findDoc(point);
    const chapter =
      state.chapters.find((item) => item.doc_id === point.doc_id) ??
      failField("doc_id");
    if (chapter.archived === true) fail("notfound.archived");
    if (doc.revision_id !== point.expected_rev) fail("conflict.stale");
    const halves =
      splitContent(doc.content, point, crypto.randomUUID()) ??
      failField("offset");
    return { chapter, halves };
  }

  // Quyển phải thuộc Truyện của ngữ cảnh, như `require_draft_volume` của lõi.
  function requireDraftHome(
    contextId: ContextId,
    volumeId: VolumeId | null,
  ): void {
    const story = state.stories.find((item) => item.context_id === contextId);
    if (!story && contextId !== SAMPLE_WORKSPACE.library_context_id)
      fail("notfound.object");
    if (
      volumeId !== null &&
      !story?.volumes.some((volume) => volume.volume_id === volumeId)
    )
      failField("volume_id");
  }

  function draftsIn(
    contextId: ContextId,
    volumeId: VolumeId | null,
  ): [DocId, SampleDoc][] {
    return (Object.entries(state.docs) as [DocId, SampleDoc][]).filter(
      ([, doc]) =>
        doc.context_id === contextId &&
        doc.archived !== true &&
        doc.draft?.volume_id === volumeId,
    );
  }

  // Quyển không còn gì, như `empty_volume` của lõi kèm điểm hỏi của mô-đun.
  function blankVolume(
    volumes: readonly Volume[],
    contextId: ContextId,
  ): Volume | undefined {
    return volumes.find(
      ({ volume_id, title, cover_asset_id }) =>
        title === "" &&
        cover_asset_id === null &&
        !state.chapters.some((item) => item.volume_id === volume_id) &&
        draftsIn(contextId, volume_id).length === 0 &&
        state.module_volumes?.includes(volume_id) !== true,
    );
  }

  // Doc của Chương mang tên Chương; Doc khác là Bản thảo mang tên của chính nó.
  function docPlace(target: DocTarget): LibDocPlaceGetRes {
    const doc = findDoc(target);
    const chapter = state.chapters.find(
      (item) => item.doc_id === target.doc_id,
    );
    const story = state.stories.find((item) =>
      chapter
        ? item.story.story_id === chapter.story_id
        : item.context_id === target.context_id,
    );
    if (!chapter) {
      const home = story?.volumes.find(
        (item) => item.volume_id === doc.draft?.volume_id,
      );
      return {
        kind: "draft",
        story_id: story?.story.story_id ?? null,
        story_title: story?.story.title ?? null,
        volume_id: home?.volume_id ?? null,
        volume_title: home?.title ?? null,
        title: doc.title ?? "",
      };
    }
    if (!story) fail("notfound.object");
    const volume = story.volumes.find(
      (item) => item.volume_id === chapter.volume_id,
    );
    return {
      kind: "chapter",
      story_id: story.story.story_id,
      story_title: story.story.title,
      volume_id: chapter.volume_id,
      volume_title: volume?.title ?? null,
      chapter_id: chapter.chapter_id,
      title: chapter.title,
      ...(chapter.archived || doc.archived ? { archived: true } : {}),
    };
  }

  // Điểm đã lưu, dời tới đầu của phiên bản đó; chưa có điểm thì đầu Doc (như `resolve_resume` của N3).
  function pointOn(target: DocTarget, saved: ResumePoint | null): ResumePoint {
    const tip = versionTip(findDoc(target), saved?.version_id ?? null);
    return {
      target,
      version_id: tip.version_id,
      revision_id: tip.revision_id,
      caret: saved?.caret ?? null,
      scroll_ratio: saved?.scroll_ratio ?? null,
    };
  }

  function attempt<T>(run: () => T): Promise<T> {
    try {
      return Promise.resolve(structuredClone(run()));
    } catch (error) {
      return rejectWith(error as AppError);
    }
  }

  const backup = sampleBackup(storage, options.backup ?? {}, () =>
    state.stories.map(({ story }) => ({
      id: story.story_id,
      title: story.title,
    })),
  );
  const hook = sampleHook();
  if (hook) {
    hook.settleBackup = (run) => backup.settle(run);
    hook.loseVaultFolder = () => backup.loseFolder();
  }
  if (options.firstRun) backup.open(FIRST_RUN_VAULT);
  let hasVaultTarget =
    options.backup?.missing !== undefined ||
    options.backup?.workspace !== undefined ||
    options.firstRun === true;
  const registry = options.backup?.registry
    ? sampleRegistry(options.backup.registry)
    : null;
  const backupReports = new Map<string, string>();
  const vaultTarget = (): VaultLastTarget | null =>
    hasVaultTarget
      ? {
          vault_folder: backup.folder(),
          folder_exists: backup.folderAvailable(),
        }
      : null;
  const exportJobs = new Map<string, SampleExportJob>();
  const pickExportFolder = (): Promise<string | null> =>
    viaHook("vaultFolderPick", {}, () =>
      Promise.resolve(
        options.backup?.picker === "cancel" ? null : "D:\\Xuất\\Chương",
      ),
    ) as Promise<string | null>;
  // Hộp lưu tệp do lõi mở; móc riêng để bộ thử giữ hộp mở hoặc bấm Hủy.
  const pickSaveFile = (suggested: string): Promise<string | null> =>
    viaHook("vaultSavePick", { suggested }, () =>
      Promise.resolve(
        options.backup?.picker === "cancel" ? null : `D:\\Gói\\${suggested}`,
      ),
    ) as Promise<string | null>;
  const savePicks = new Map<
    string,
    { readonly path: string; readonly existed: boolean } | null
  >();
  const savedPackages = new Set<string>();
  function queueExport(
    jobId: string,
    fileNames: string[],
    conflict: boolean,
    doneReceipt: JsonValue | null,
    packagePath: string | null = null,
  ): void {
    exportJobs.set(jobId, {
      phase: "queued",
      item_count: 0,
      receipt: null,
      error: null,
      polls: 0,
      conflict,
      doneReceipt,
      packagePath,
      exports: true,
      fileNames,
    });
  }
  const publications = (id: string): PublicationState =>
    ((state.publications ??= {})[id] ??= {
      records: [],
      targets: [],
      readiness: [],
      untargeted: [],
    });
  const allPages = () => Object.values(state.publications ?? {});
  const milestones = (state.milestones ??= []);
  const pins = (state.pins ??= []);
  function milestone(id: string): JourMilestone {
    const item = milestones.find((m) => m.milestone_id === id);
    if (!item) fail("notfound.object");
    return item;
  }

  function noteBook(session_id: string) {
    const known = SAMPLE_WORKSPACE.act_sessions.some(
      (s) => s.session_id === session_id && s.session_kind === "writing",
    );
    if (!known) return fail("notfound.object");
    return ((state.sessionNotes ??= {})[session_id] ??= { last: 0, notes: [] });
  }

  // Như lõi: sửa hay xóa không có biên nhận, gửi lại lượt xóa đã xong thì ghi chú không còn.
  function changeNote(
    session_id: string,
    note_no: number,
    change: (notes: JourNote[], index: number) => void,
  ) {
    return attempt(() => {
      if (options.readOnly) fail("vault.read_only");
      const { notes } = noteBook(session_id);
      const index = notes.findIndex((note) => note.note_no === note_no);
      if (index < 0) fail("notfound.object");
      change(notes, index);
      persist();
      return {};
    });
  }

  function writingSessions(scope: JourOutputScope) {
    return SAMPLE_WORKSPACE.act_sessions.filter(
      (s) =>
        !options.empty &&
        s.session_kind === "writing" &&
        (scope === "all" ||
          (scope === "standalone"
            ? s.scope_id === null
            : "story" in scope
              ? s.scope_id === scope.story
              : state.chapters.some(
                  (chapter) =>
                    chapter.doc_id === s.doc_id &&
                    chapter.volume_id === scope.volume,
                ))),
    );
  }

  function timelines(): TlTimeline[] {
    return (state.timelines ??= SAMPLE_WORKSPACE.tl_timelines.flatMap(
      ({ context_id, timeline_id, name }) => {
        const story = state.stories.find((s) => s.context_id === context_id);
        return story
          ? [
              {
                context_id: story.context_id,
                timeline_id,
                name,
                kind: "story" as const,
              },
            ]
          : [];
      },
    ));
  }
  const timelineBook = () => (state.timelineBook ??= seedTimelineBook());
  function ensureTimeline(
    id: string,
    context_id: ContextId,
    name: string,
  ): TlTimeline {
    if (options.readOnly) fail("vault.read_only");
    const independent = context_id === SAMPLE_WORKSPACE.library_context_id;
    if (!independent && !state.stories.some((s) => s.context_id === context_id))
      fail("notfound.object");
    const rows = timelines();
    const found = rows.find(
      (t) =>
        t.context_id === context_id && (!independent || t.timeline_id === id),
    );
    if (found) return found;
    const timeline: TlTimeline = {
      context_id,
      timeline_id: id,
      name,
      kind: independent ? "standalone" : "story",
    };
    if (independent) rows.unshift(timeline);
    else rows.push(timeline);
    return timeline;
  }
  // Đích của nơi dùng Ý tưởng: Chương, bản thảo hoặc cảnh của bản mẫu (P-E06).
  function useTarget(id: string): SampleUseTarget | undefined {
    const chapter = state.chapters.find((item) => item.chapter_id === id);
    const doc = state.docs[id];
    const scene = timelineBook().scenes.find((item) => item.scene_id === id);
    const contextId = (doc ?? scene)?.context_id;
    const home = state.stories.find((item) =>
      chapter
        ? item.story.story_id === chapter.story_id
        : item.context_id === contextId,
    );
    // Nháp rời ở Thư viện không thuộc Truyện nào (phiếu P-F12).
    const loose = contextId === SAMPLE_WORKSPACE.library_context_id;
    if (!(home || loose) || !(chapter ?? doc ?? scene)) return undefined;
    const archived = (chapter ?? doc ?? scene)?.archived === true;
    return {
      target_kind: chapter ? "chapter" : doc ? "doc" : "tl_scene",
      target_state: archived ? "archived" : "available",
      target_title: (chapter ?? doc ?? scene)?.title ?? null,
      chapter_no: chapter?.chapter_no ?? null,
      story_id: home?.story.story_id ?? null,
      story_title: home?.story.title ?? null,
      context_id: home?.context_id ?? SAMPLE_WORKSPACE.library_context_id,
      open_doc_id: archived
        ? null
        : chapter
          ? chapter.doc_id
          : doc
            ? (id as DocId)
            : null,
    };
  }
  const openVaultId = () =>
    backup.folder() === INITIAL_VAULT ? SAMPLE_VAULT_ID : OTHER_VAULT_ID;
  const settingKey = (key: string, target: CfgLocalTarget | null = null) =>
    JSON.stringify([
      STORAGE_KEY,
      backup.folder(),
      key,
      ...(target && target.kind !== "library" ? [target.id] : []),
    ]);
  // C1: móc thử có thể giữ cả hai lượt tới sau khi đổi kho. Chốt đích lúc gửi,
  // trước viaHook. Lượt gửi lại dùng cùng op_id, lựa chọn mới thay nó chỉ ở đúng đích.
  const latestSetting = new Map<string, string>();
  const cfgLocalSet: WritingCommands["cfgLocalSet"] = (req) => {
    const destination = settingKey(req.key, req.target);
    latestSetting.set(destination, req.op_id);
    const apply: WritingCommands["cfgLocalSet"] = ({ op_id, value }) => {
      if (options.readOnly) return rejectWith(appError("vault.read_only"));
      return once(op_id, () => {
        if (latestSetting.get(destination) === op_id)
          storage.setItem(destination, JSON.stringify(value));
        return { value };
      });
    };
    return wrapSampleCommands({ cfgLocalSet: apply }).cfgLocalSet(req);
  };
  const goals = (state.goals ??= []);
  const goalPins = (state.goalPins ??= []);
  function goalById(id: string): SampleGoal {
    const item = goals.find((g) => g.goal_id === id);
    if (!item) fail("notfound.object");
    return item;
  }
  // Kỳ của lõi: tuần từ thứ Hai tới Chủ nhật, tháng theo lịch.
  function goalDays({ period }: JourGoal, day: string): string[] {
    const at = new Date(`${day}T00:00:00Z`);
    const shift = (days: number) => at.setUTCDate(at.getUTCDate() + days);
    if (period === "week") shift(-((at.getUTCDay() + 6) % 7));
    else if (period === "month") at.setUTCDate(1);
    const month = at.getUTCMonth();
    const days: string[] = [];
    do {
      days.push(at.toISOString().slice(0, 10));
      shift(1);
    } while (
      (period === "week" && days.length < 7) ||
      (period === "month" && at.getUTCMonth() === month)
    );
    return days;
  }
  // Đọc không chốt đoạn đã hẹn.
  function goalAt(stored: SampleGoal, day: string): JourGoal {
    const goal = { ...stored };
    delete goal.segments;
    return goal.state === "active" &&
      goal.waiting &&
      goal.waiting.start_day <= day
      ? { ...goal, target: goal.waiting.target, waiting: null }
      : goal;
  }
  // Các ngày của kỳ có mục tiêu, kèm đoạn chỉ tiêu đang áp; ngày trước khi đặt mục tiêu không có, như lõi.
  function scheduledDays(goal: SampleGoal, period: readonly string[]) {
    const { waiting, state: goalState, segments } = goal;
    const due =
      waiting && goalState === "active" ? [{ ...waiting, paused: false }] : [];
    // Mục tiêu dựng sẵn không kèm đoạn thì coi như đã có từ trước kỳ.
    const applied = segments ?? [
      { start_day: "", target: goal.target, paused: goalState === "paused" },
    ];
    return period.flatMap((day) => {
      const segment = [...applied, ...due].findLast(
        ({ start_day }) => start_day <= day,
      );
      return segment ? [{ day, ...segment }] : [];
    });
  }
  // Chốt đoạn đã tới ngày hẹn trước một lượt ghi, như lõi.
  function settleGoal(goal: SampleGoal, today: string): void {
    const { waiting } = goal;
    if (goal.state === "active" && waiting && waiting.start_day <= today)
      goal.segments?.push({ ...waiting, paused: false });
    Object.assign(goal, goalAt(goal, today));
  }
  const { draftEntered, ...ideas } = sampleIdeas(
    storage,
    SAMPLE_WORKSPACE.library_id,
    () => state.stories.map((s) => s.story),
    {
      find: useTarget,
      chapterOf: (id) =>
        state.chapters.find((c) => c.chapter_id === id || c.doc_id === id)
          ?.chapter_id,
      scenesOf: (chapterId) => {
        const chapter = state.chapters.find((c) => c.chapter_id === chapterId);
        const home = state.stories.find(
          ({ story }) => story.story_id === chapter?.story_id,
        );
        return chapter && home && options.timelineOff !== true
          ? writtenIn(home.context_id, chapter.chapter_id)
          : [];
      },
      createDraft(id, scopeId, title, lines) {
        if (options.readOnly === true) fail("vault.read_only");
        const context_id =
          state.stories.find(({ story }) => story.story_id === scopeId)
            ?.context_id ?? SAMPLE_WORKSPACE.library_context_id;
        state.docs[id] = {
          context_id,
          version_id: crypto.randomUUID(),
          revision_id: crypto.randomUUID(),
          content: {
            type: "doc",
            content: lines.map((text) => ({
              type: "paragraph",
              attrs: { id: crypto.randomUUID() },
              content: text ? [{ type: "text", text }] : [],
            })),
          },
          title,
          draft: { volume_id: null },
          updated_utc_ms: Date.now(),
          blank_history: false,
        };
        persist();
        return context_id;
      },
    },
    fail,
  );
  function chapterDoc(
    contextId: ContextId,
    wanted: { chapter_id: ChapterId } | { doc_id: DocId },
  ): SampleChapterDoc | null {
    const chapter = state.chapters.find((item) =>
      "chapter_id" in wanted
        ? item.chapter_id === wanted.chapter_id
        : item.doc_id === wanted.doc_id,
    );
    const doc_id = chapter?.doc_id;
    if (!chapter || chapter.archived || !doc_id) return null;
    const doc = findDoc({ context_id: contextId, doc_id });
    return {
      doc_id,
      revision_id: doc.revision_id,
      volume_id: chapter.volume_id,
      paragraphs: paragraphsOf(doc.content),
    };
  }
  const { writtenIn, narrative, ...scenes } = sampleTimelines({
    book: timelineBook,
    persist,
    once,
    read: libraryRead,
    timelines,
    outline(contextId) {
      if (contextId === SAMPLE_WORKSPACE.library_context_id)
        return { volumes: [], chapters: [] };
      const story = state.stories.find((s) => s.context_id === contextId);
      if (!story) return null;
      return {
        volumes: story.volumes,
        chapters: chaptersOf(story.story.story_id)
          .filter(({ archived }) => !archived)
          .map(({ chapter_id, volume_id, title }) => ({
            chapter_id,
            volume_id,
            title,
          })),
      };
    },
    chapterDoc,
    narrative(storyId) {
      const story = state.stories.find((s) => s.story.story_id === storyId);
      if (!story) return null;
      return {
        context_id: story.context_id,
        volumes: story.volumes,
        chapters: chaptersOf(storyId)
          .filter(({ archived }) => !archived)
          .map(({ chapter_id, kind_id, chapter_no, title, volume_id }) => ({
            chapter_id,
            kind_id,
            number: chapter_no,
            title,
            volume_id,
            doc: chapterDoc(story.context_id, { chapter_id }),
          })),
      };
    },
    enabled: options.timelineOff !== true,
    ensureStoryTimeline: (contextId, name) =>
      ensureTimeline(newOpId(), contextId, name),
    readOnly: options.readOnly === true,
    fail,
  });
  const propositions = samplePropositions({
    book: () => (state.propositions ??= []),
    once,
    read: libraryRead,
    narrative: (contextId) => {
      const story = state.stories.find((s) => s.context_id === contextId);
      return story ? narrative(story.story.story_id).chapters : null;
    },
    timelineOn: options.timelineOff !== true,
    enabled: () => options.propositionsOff !== true,
    profileTitle: (id) => wiki.get(id)?.title ?? null,
    storyOf: (contextId) =>
      state.stories.find((s) => s.context_id === contextId)?.story ?? null,
    readOnly: options.readOnly === true,
    fail,
  });
  const archive = (state.archive ??= { rows: [], restored: {} });
  const removal = sampleRemoval<SampleChapter>({
    stories: () => state.stories,
    chaptersOf,
    place: placeChapters,
    docs: state.docs,
    removed: (archive.removed ??= {}),
    rows: () => archive.rows,
    fail,
  });
  // Như `require_target` của lõi: mở theo không gian hay đặt điểm vào Doc đã cất thì bị từ chối (phiếu P-F20).
  const requireInUse = ({ doc_id }: DocTarget) => {
    if (removal.holding(doc_id)) fail("notfound.archived");
  };
  const commands: Omit<WritingCommands, "cfgLocalSet"> = {
    ...ideas,
    ...scenes,
    ...propositions.commands,
    ...wiki.commands,
    ...sampleArchive({
      state: archive,
      removal,
      propositions: propositions.links,
      ideas,
      scenes,
      read: libraryRead,
      write: writeOnce,
      wiki: wiki.commands,
      fail,
    }),
    cfgLocalGet({ key, target }) {
      // Như lõi: Quyển, rồi Truyện chứa nó, rồi Thư viện.
      const home =
        target?.kind === "volume"
          ? state.stories.find(({ volumes }) =>
              volumes.some(({ volume_id }) => volume_id === target.id),
            )
          : undefined;
      const chain: (CfgLocalTarget | null)[] = [
        target,
        home ? { kind: "story", id: home.story.story_id } : null,
        null,
      ];
      const stored = chain
        .map(
          (scope) =>
            JSON.parse(
              storage.getItem(settingKey(key, scope)) ?? "null",
            ) as unknown,
        )
        .find((value) => value !== null) as
        | Awaited<ReturnType<WritingCommands["cfgLocalGet"]>>["value"]
        | undefined;
      // Như lõi: chưa đặt thì trả mặc định của danh mục.
      return Promise.resolve({
        value: stored ?? CATALOG_DEFAULTS[key] ?? null,
      });
    },
    edCheckDismissalList: ({ context_id, doc_id }) =>
      libraryRead(() => ({
        dismissals: (state.checkDismissals ?? [])
          .filter(
            (row) =>
              row.context_id === context_id &&
              (row.item.scope === "story" || row.item.doc_id === doc_id),
          )
          .map(({ item }) => item),
      })),
    edCheckDismissalAdd: (req) =>
      writeOnce(req.op_id, () => {
        const { context_id, scope, key, title, detail } = req;
        const rows = (state.checkDismissals ??= []);
        if (
          scope === "story" &&
          context_id === SAMPLE_WORKSPACE.library_context_id
        )
          fail("input.invalid");
        const item: CheckDismissal = {
          dismissal_id: req.op_id,
          scope,
          doc_id: scope === "story" ? null : req.doc_id,
          key,
          paragraph_ids: [...new Set(req.paragraph_ids)].sort(),
          title,
          detail,
          created_utc_ms: Date.now(),
        };
        // Cùng một điều thì trả dòng đang có.
        const same = rows.find(
          (row) =>
            row.context_id === context_id &&
            row.item.scope === scope &&
            row.item.doc_id === item.doc_id &&
            row.item.key === key &&
            row.item.paragraph_ids.join() === item.paragraph_ids.join(),
        );
        if (!same) rows.push({ context_id, item });
        return { dismissal: same?.item ?? item };
      }),
    edCheckDismissalRemove: ({ op_id, dismissal_id }) =>
      writeOnce(op_id, () => {
        state.checkDismissals = (state.checkDismissals ?? []).filter(
          ({ item }) => item.dismissal_id !== dismissal_id,
        );
        return { dismissal_id };
      }),
    jourGoalList: ({ scope, today, include_archived }) =>
      libraryRead(() => ({
        goals: goals
          .filter(
            (g) =>
              (include_archived || g.state !== "archived") &&
              (!scope ||
                (g.scope !== "all" &&
                  "story" in g.scope &&
                  g.scope.story === scope)),
          )
          .map((g) => goalAt(g, today)),
      })),
    jourGoalPinList: ({ today }) =>
      libraryRead(() => ({
        pins: goals
          .filter((g) => g.pinned && g.state !== "archived")
          .map((g, sort) => ({ goal: goalAt(g, today), sort })),
      })),
    jourGoalProgressGet: ({ goal_id, day }) =>
      libraryRead(() => {
        const goal = goalById(goal_id);
        const period = goalDays(goal, day);
        const days = scheduledDays(goal, period);
        // Chỉ tiêu chia theo số ngày có mục tiêu và không tạm dừng, làm tròn lên một lần (`prorated_target`).
        const weighted = days
          .filter(({ paused }) => !paused)
          .reduce((sum, { target }) => sum + target, 0);
        return {
          start_day: period[0] ?? day,
          end_day: period.at(-1) ?? day,
          target: Math.ceil(weighted / period.length),
          days: days.map(({ day: item, target, paused }) => ({
            day: item,
            segment_target: target,
            value: paused ? null : 0,
            status: paused ? ("paused" as const) : ("measured" as const),
          })),
        };
      }),
    jourGoalCreate: ({
      op_id,
      start_day,
      measure,
      period,
      scope,
      target,
      pin,
    }) =>
      once(op_id, () => {
        goals.push({
          goal_id: op_id,
          measure,
          period,
          scope,
          target,
          pinned: pin,
          state: "active",
          waiting: null,
          created_utc_ms: Date.now(),
          segments: [{ start_day, target, paused: false }],
        });
        if (pin) goalPins.push(op_id);
        return { goal_id: op_id };
      }),
    jourGoalTargetSet: ({ op_id, goal_id, target, today, effective_day }) =>
      once(op_id, () => {
        const goal = goalById(goal_id);
        const next = new Date(goalDays(goal, today).at(-1) ?? today);
        next.setUTCDate(next.getUTCDate() + 1);
        settleGoal(goal, today);
        // Lõi không đổi số trước ngày đầu của đoạn đang áp.
        const applied = goal.segments?.at(-1);
        if (effective_day && applied && effective_day < applied.start_day)
          fail("input.invalid");
        goal.waiting = {
          target,
          start_day: effective_day ?? next.toISOString().slice(0, 10),
        };
        return {};
      }),
    jourGoalPausedSet: ({ op_id, goal_id, today, paused }) =>
      once(op_id, () => {
        const goal = goalById(goal_id);
        // Tiếp tục thì nhận chỉ tiêu đã tới ngày hẹn, như lõi; các ngày đã tạm dừng vẫn là tạm dừng.
        if (!paused) {
          const { waiting } = goal;
          if (goal.state === "paused" && waiting && waiting.start_day < today)
            goal.waiting = { ...waiting, start_day: today };
          goal.state = "active";
        }
        settleGoal(goal, today);
        goal.state = paused ? "paused" : "active";
        goal.segments?.push({ start_day: today, target: goal.target, paused });
        return {};
      }),
    jourGoalArchive: ({ op_id, goal_id }) =>
      once(op_id, () => {
        goalById(goal_id).state = "archived";
        return {};
      }),
    jourGoalRestore: ({ op_id, goal_id }) =>
      once(op_id, () => {
        // Như lõi: đang dùng hay tạm dừng thì giữ nguyên; lấy lại từ Lưu trữ thì về đúng trạng thái trước đó.
        const goal = goalById(goal_id);
        if (goal.state === "archived")
          goal.state = goal.segments?.at(-1)?.paused ? "paused" : "active";
        return {};
      }),
    tlTimelineAllList: () =>
      libraryRead(() => {
        const stories = state.stories.map(({ story, context_id }) => ({
          story_id: story.story_id,
          title: story.title,
          context_id,
        }));
        const byTitle = (a: string | null, b: string | null) => {
          if (a === b) return 0;
          if (a === null || b === "") return -1;
          if (b === null || a === "") return 1;
          const left = foldVi(a),
            right = foldVi(b);
          return left === right ? 0 : left < right ? -1 : 1;
        };
        stories.sort(
          (a, b) =>
            byTitle(a.title, b.title) || a.story_id.localeCompare(b.story_id),
        );
        const rows = timelines().map((timeline) => {
          const owner = stories.find(
            (s) => s.context_id === timeline.context_id,
          );
          return {
            ...timeline,
            story_id: owner?.story_id ?? null,
            story_title: owner?.title ?? null,
            scene_count: timelineBook().scenes.filter(
              (s) => s.timeline_id === timeline.timeline_id && !s.archived,
            ).length,
          };
        });
        return {
          enabled: options.timelineOff !== true,
          library_context_id: SAMPLE_WORKSPACE.library_context_id,
          stories,
          timelines: rows.sort(
            (a, b) =>
              byTitle(a.story_title, b.story_title) ||
              a.timeline_id.localeCompare(b.timeline_id),
          ),
        };
      }),
    tlTimelineList: ({ context_id }) =>
      libraryRead(() => ({
        timelines: timelines().filter((t) => t.context_id === context_id),
      })),
    tlTimelineCreate: async ({ op_id, context_id, name }) =>
      once(op_id, () => ({
        timeline: ensureTimeline(op_id, context_id, name),
      })),
    tlTimelineRename: async ({ op_id, context_id, timeline_id, name }) =>
      once(op_id, () => {
        if (options.readOnly) fail("vault.read_only");
        if (!name.trim()) fail("input.invalid");
        const timeline =
          timelines().find(
            (t) => t.context_id === context_id && t.timeline_id === timeline_id,
          ) ?? fail("notfound.object");
        timeline.name = name;
        return {};
      }),
    ...terms,
    jourSessionList: ({ from_day, through_day, filter }) =>
      libraryRead(() => {
        const inScope = writingSessions(filter);
        const listed = inScope
          .filter((s) => s.local_day >= from_day && s.local_day <= through_day)
          .sort((a, b) => b.started_utc_ms - a.started_utc_ms);
        // Như lõi: chỉ kỳ trống mới có phiên gần nhất.
        const days = listed.length
          ? []
          : inScope.map((s) => s.local_day).sort();
        return {
          sessions: listed.map((s) => {
            const spans = SAMPLE_WORKSPACE.act_spans.filter(
              (span) => span.session_id === s.session_id,
            );
            const active_ms = spans.length
              ? spans.reduce((sum, span) => sum + span.measured_ms, 0)
              : null;
            return {
              session_id: s.session_id,
              doc_id: s.doc_id as DocId,
              scope_id: s.scope_id,
              local_day: s.local_day,
              started_utc_ms: s.started_utc_ms,
              ended_utc_ms: s.ended_utc_ms,
              open: false,
              end_estimated: false,
              active_ms,
              total_active_ms: active_ms,
              targets: [],
              docs: [
                {
                  doc_id: s.doc_id as DocId,
                  story_id: s.scope_id as StoryId | null,
                  words: Math.round((active_ms ?? 0) / 3_000),
                  active_ms,
                },
              ],
              note_count: noteBook(s.session_id).notes.length,
            };
          }),
          nearest_before_day: days.findLast((day) => day < from_day) ?? null,
          nearest_after_day: days.find((day) => day > through_day) ?? null,
        };
      }),
    jourNoteList: ({ session_id }) =>
      libraryRead(() => ({ notes: noteBook(session_id).notes })),
    jourNoteLatestGet: ({ doc_id }) =>
      libraryRead(() => {
        const [latest] = SAMPLE_WORKSPACE.act_sessions
          .filter((s) => s.session_kind === "writing" && s.doc_id === doc_id)
          .flatMap(({ session_id, local_day }) =>
            noteBook(session_id).notes.map((note) => ({
              session_id,
              local_day,
              ...note,
            })),
          )
          .sort(
            (a, b) =>
              b.created_utc_ms - a.created_utc_ms || b.note_no - a.note_no,
          );
        return { note: latest ?? null };
      }),
    jourNoteAdd: ({ op_id, session_id, body, created_utc_ms }) =>
      writeOnce(op_id, () => {
        const book = noteBook(session_id);
        book.last += 1;
        book.notes.push({
          note_no: book.last,
          body,
          created_utc_ms: created_utc_ms ?? Date.now(),
        });
        return { note_no: book.last };
      }),
    jourNoteEdit: ({ session_id, note_no, body }) =>
      changeNote(session_id, note_no, (notes, index) => {
        const note = notes[index];
        if (note) notes[index] = { ...note, body };
      }),
    jourNoteDelete: ({ session_id, note_no }) =>
      changeNote(session_id, note_no, (notes, index) => {
        notes.splice(index, 1);
      }),
    // Bộ mẫu không có số chữ và không có phần viết ở hồ sơ: mỗi phút của phiên tính là 20 tiếng, phần Wiki bằng 0.
    jourOutputGet: ({ scope, from, to, include_wiki }) =>
      libraryRead(() => {
        const volume =
          typeof scope === "object" && "volume" in scope ? scope.volume : null;
        if (include_wiki && (scope === "standalone" || volume !== null))
          failField("include_wiki");
        const sessions = writingSessions(scope);
        const amounts = (of: typeof sessions) => {
          const minutes = SAMPLE_WORKSPACE.act_spans
            .filter((span) => of.some((s) => s.session_id === span.session_id))
            .reduce((sum, span) => sum + span.measured_ms / 60_000, 0);
          return {
            words: Math.round(minutes * 20),
            minutes: volume === null ? minutes : null,
            sessions: of.length,
            ...(include_wiki && { wiki_words: 0, wiki_minutes: 0 }),
          };
        };
        const days = [];
        for (
          let at = Date.parse(from);
          at <= Date.parse(to);
          at += 86_400_000
        ) {
          const day = new Date(at).toISOString().slice(0, 10);
          days.push({
            day,
            amounts: amounts(sessions.filter((s) => s.local_day === day)),
            status: "measured" as const,
          });
        }
        return {
          days,
          total: amounts(
            sessions.filter((s) => s.local_day >= from && s.local_day <= to),
          ),
        };
      }),
    jourMilestoneList: ({ filter }) =>
      libraryRead(() => ({
        milestones: milestones.filter(
          (m) =>
            filter === "all" ||
            (filter === "personal"
              ? m.scope === "personal"
              : m.scope !== "personal" && m.scope.story === filter.story),
        ),
      })),
    jourPinList: () =>
      libraryRead(() => ({
        pins: pins
          .map((id, sort) => ({ milestone: milestone(id), sort }))
          .filter((p) => !p.milestone.hidden),
      })),
    jourMilestoneCreate: ({ op_id, name, scope }) =>
      once(op_id, () => {
        milestones.push({
          milestone_id: op_id,
          name,
          scope,
          hidden: false,
          reached_day: null,
          created_utc_ms: Date.now(),
        });
        return { milestone_id: op_id };
      }),
    jourMilestoneRename: ({ op_id, milestone_id, name }) =>
      once(op_id, () => {
        milestone(milestone_id).name = name;
        return {};
      }),
    jourMilestoneHiddenSet: ({ op_id, milestone_id, hidden }) =>
      once(op_id, () => {
        milestone(milestone_id).hidden = hidden;
        return {};
      }),
    jourPinAdd: ({ op_id, milestone_id }) =>
      once(op_id, () => {
        milestone(milestone_id);
        if (!pins.includes(milestone_id)) pins.push(milestone_id);
        return {};
      }),
    jourPinRemove: ({ op_id, milestone_id }) =>
      once(op_id, () => {
        const i = pins.indexOf(milestone_id);
        if (i >= 0) pins.splice(i, 1);
        return {};
      }),
    pubStoryProgressGet: ({ context_id }) =>
      libraryRead(() => {
        const story = state.stories.find((s) => s.context_id === context_id);
        if (!story) return fail("notfound.object");
        const { saves, ...page } = structuredClone(publications(context_id));
        const chapters = state.chapters
          .filter((c) => !c.archived && c.story_id === story.story.story_id)
          .sort((a, b) => a.sort_key.localeCompare(b.sort_key))
          .map((c) => {
            const doc = c.doc_id && state.docs[c.doc_id];
            return {
              ...toChapter(c),
              stage: workingStage(marksOf(state.marks ?? [], c.chapter_id)),
              saves: saves?.[c.chapter_id] ?? [],
              revisions:
                doc && doc.versions
                  ? publishableRevisions(doc.versions.list)
                  : doc && !doc.blank_history
                    ? [
                        {
                          revision_id: doc.revision_id,
                          version_no: 1,
                          pickable: true,
                        },
                      ]
                    : [],
            };
          });
        return {
          enabled: true,
          language_tag: "vi",
          story_title: story.story.title,
          volumes: story.volumes,
          chapters,
          ...page,
          chapter_targets: chapterTargets(
            page,
            chapters.map((item) => item.chapter_id),
            (chapter_id, revision_id, against) => {
              const doc = docOf(chapter_id);
              const then = doc && savedContent(doc, revision_id);
              if (!doc || then === undefined) return "unknown";
              const now =
                against === "main"
                  ? versionTip(doc, null).content
                  : doc.content;
              return JSON.stringify(then) === JSON.stringify(now)
                ? "no"
                : "yes";
            },
          ),
        };
      }),
    pubTargetCreate: (req) =>
      once(req.op_id, () => {
        const page = publications(findStory(req.story_id).context_id);
        page.targets.push({
          target_id: req.op_id,
          name: req.name,
          is_default: !page.targets.length,
        });
        return { target_id: req.op_id };
      }),
    pubTargetRename: (req) =>
      once(req.op_id, () => {
        if (!req.name.trim()) return failField("name");
        const found = allPages()
          .flatMap((page) => page.targets)
          .find((t) => t.target_id === req.target_id);
        if (!found) return fail("notfound.object");
        found.name = req.name;
        return {};
      }),
    pubTargetDefaultSet: (req) =>
      once(req.op_id, () => {
        const page = allPages().find((item) =>
          item.targets.some((t) => t.target_id === req.target_id),
        );
        if (!page) return fail("notfound.object");
        for (const target of page.targets)
          target.is_default = target.target_id === req.target_id;
        return {};
      }),
    pubRecordAdd: (req) =>
      once(req.op_id, () => {
        const page = publications(req.context_id);
        if (
          !page.targets.some(
            (t) => t.is_default && t.target_id === req.target_id,
          )
        )
          return fail("conflict.state");
        page.records.push({
          ...req,
          publication_id: req.op_id,
          record_kind: "publish",
          replaces_publication_id: null,
          revision_id: req.revisions[0]?.revision_id ?? null,
          local_day: Math.floor(
            (req.published_utc_ms + req.tz_offset_min * 60000) / 86400000,
          ),
          recorded_utc_ms: Date.now(),
          ...sampleRecordedNumber(
            state.chapters.find((c) => c.chapter_id === req.chapter_id),
          ),
        });
        page.readiness = page.readiness.filter(
          (r) =>
            r.chapter_id !== req.chapter_id || r.target_id !== req.target_id,
        );
        return { publication_id: req.op_id };
      }),
    pubRecordAddMany: (req) =>
      once(req.op_id, (): PubRecordAddManyRes => {
        const page = publications(req.context_id);
        if (
          !page.targets.some(
            (t) => t.is_default && t.target_id === req.target_id,
          )
        )
          return fail("conflict.state");
        const taken = req.items.filter((item) =>
          page.records.some(
            (r) =>
              r.chapter_id === item.chapter_id &&
              r.target_id === req.target_id &&
              r.language_tag === req.language_tag,
          ),
        );
        if (taken.length)
          return {
            kind: "blocked",
            chapters: taken.map(({ chapter_id }) => ({
              chapter_id,
              title:
                state.chapters.find((c) => c.chapter_id === chapter_id)
                  ?.title ?? "",
            })),
          };
        const ids = req.items.map((item) => {
          const publication_id = crypto.randomUUID();
          page.records.push({
            publication_id,
            chapter_id: item.chapter_id,
            target_id: req.target_id,
            language_tag: req.language_tag,
            record_kind: "publish",
            replaces_publication_id: null,
            published_utc_ms: item.date.published_utc_ms,
            published_link: null,
            revision_id: item.revisions[0]?.revision_id ?? null,
            local_day: Math.floor(
              (item.date.published_utc_ms + item.date.tz_offset_min * 60000) /
                86400000,
            ),
          });
          return publication_id;
        });
        (page.batches ??= {})[req.op_id] = ids;
        const written = new Set(req.items.map((item) => item.chapter_id));
        page.readiness = page.readiness.filter(
          (r) => !written.has(r.chapter_id) || r.target_id !== req.target_id,
        );
        return { kind: "recorded", batch_id: req.op_id };
      }),
    pubRecordBind: (req) =>
      once(req.op_id, () => {
        const item = allPages()
          .flatMap((p) => p.records)
          .find((r) => r.publication_id === req.publication_id);
        if (!item) return fail("notfound.object");
        item.revision_id = req.revisions[0]?.revision_id ?? null;
        return {};
      }),
    pubRecordUpdate: (req) =>
      once(req.op_id, () => {
        const page = allPages().find((p) =>
          p.records.some((r) => r.publication_id === req.publication_id),
        );
        const item = page?.records.find(
          (r) => r.publication_id === req.publication_id,
        );
        if (!item)
          return fail(
            allPages().some((p) => p.voided?.includes(req.publication_id))
              ? "conflict.state"
              : "notfound.object",
          );
        item.published_link = req.published_link;
        if (req.revisions)
          item.revision_id = req.revisions[0]?.revision_id ?? null;
        if (req.date) {
          item.published_utc_ms = req.date.published_utc_ms;
          item.local_day = Math.floor(
            (req.date.published_utc_ms + req.date.tz_offset_min * 60000) /
              86400000,
          );
        }
        return {};
      }),
    pubRecordVoid: (req) =>
      once(req.op_id, () => {
        const page = publications(req.context_id);
        const { id } = req.pick;
        if (page.voided?.includes(id)) return {};
        const ids =
          req.pick.kind === "batch"
            ? (page.batches?.[id] ?? []).filter((item) =>
                page.records.some((r) => r.publication_id === item),
              )
            : [id].filter((item) =>
                page.records.some((r) => r.publication_id === item),
              );
        if (!ids.length) return fail("notfound.object");
        if (
          page.records.some(
            (r) =>
              r.replaces_publication_id !== null &&
              ids.includes(r.replaces_publication_id) &&
              !ids.includes(r.publication_id),
          )
        )
          return fail("conflict.state");
        page.records = page.records.filter(
          (r) => !ids.includes(r.publication_id),
        );
        (page.voided ??= []).push(id);
        return {};
      }),
    pubReadinessConfirm: (req) =>
      once(req.op_id, () => {
        const page = publications(req.context_id);
        if (
          !page.targets.some(
            (t) => t.is_default && t.target_id === req.target_id,
          )
        )
          return fail("conflict.state");
        page.readiness = page.readiness.filter(
          (r) => r.chapter_id !== req.chapter_id,
        );
        page.readiness.push({ ...req, progress_id: req.op_id });
        return { progress_id: req.op_id };
      }),
    pubReadinessRevoke: (req) =>
      once(req.op_id, () => {
        for (const page of allPages())
          page.readiness = page.readiness.filter(
            (r) => r.progress_id !== req.progress_id,
          );
        return {};
      }),
    libProgressRevoke: (req) =>
      once(req.op_id, () => {
        for (const page of allPages())
          page.untargeted = page.untargeted.filter(
            (r) => r.progress_id !== req.progress_id,
          );
        return {};
      }),
    // Như bản dựng trên máy người làm; `?commit=` giả bản của workflow bộ cài.
    vaultAppInfoGet: () =>
      Promise.resolve({ version: "0.1.0", commit: options.commit ?? null }),
    // `?failures=1`: máy đã ghi một lần lưu và một lần phục hồi lỗi.
    cfgDiagReportGet: () =>
      Promise.resolve({
        failures: options.failures
          ? [
              {
                kind: "save_recovered",
                code: "db.disk_full",
                duration_ms: 40_200,
                recorded_utc_ms: new Date(2026, 11, 30, 21, 40).getTime(),
              },
              {
                kind: "restore_failed",
                code: "io.unreadable",
                duration_ms: 2_000,
                recorded_utc_ms: new Date(2026, 11, 31, 8, 0).getTime(),
              },
            ]
          : [],
      }),
    vaultLastGet: () =>
      Promise.resolve({
        last_opened: vaultTarget(),
        last_attempt: vaultTarget(),
      }),
    vaultRegistryList: () =>
      Promise.resolve(
        registry?.list() ?? {
          vaults: backup.vaults(),
          rebuilt: false,
          unreadable_count: 0,
        },
      ),
    vaultWorkspaceCheck: ({ backup_folder }) =>
      Promise.resolve(backup.check(backup_folder)),
    vaultReplacedFolderShow: () => Promise.resolve({}),
    vaultRegistrySetPrimary: ({ vault_folder, take_backup_destination }) => {
      const result = backup.setPrimary(vault_folder, take_backup_destination);
      return result === null
        ? rejectWith(appError("vault.not_found"))
        : Promise.resolve(result);
    },
    vaultOpen: ({ vault_folder, create_new, workspace }) => {
      if (registry !== null && vault_folder === null && registry.waiting()) {
        return registry.readable()
          ? Promise.resolve({ status: "cancelled" })
          : rejectWith(appError("io.unreadable"));
      }
      const listed = registry?.open({ vault_folder, workspace }) ?? false;
      if (workspace !== undefined && !listed) {
        return rejectWith(appError("vault.not_found"));
      }
      if (vault_folder === null && options.backup?.found && !hasVaultTarget) {
        return Promise.resolve({ status: "cancelled" });
      }
      // Không có `?backup-found=` thì mọi thư mục coi như đã có trong sổ, như trước P-E71.
      if (
        options.backup?.found &&
        vault_folder !== null &&
        !backup.registered(vault_folder) &&
        create_new !== true
      ) {
        return Promise.resolve({
          status: "unknown",
          vault_folder,
          backup: backup.found(),
        });
      }
      if (
        options.backup?.missing === "no-workspace" &&
        !backup.folderAvailable() &&
        vault_folder === null
      ) {
        return rejectWith(appError("vault.not_found"));
      }
      if (backup.unreadable(vault_folder)) {
        return rejectWith(appError("io.unreadable"));
      }
      backup.open(vault_folder);
      if (vault_folder !== null) hasVaultTarget = true;
      const target = vaultTarget();
      return Promise.resolve({
        status: "opened",
        vault_id: SAMPLE_VAULT_ID,
        format_version: 1,
        unknown_capabilities: [],
        vault_status: {
          folder_exists: backup.folderAvailable(),
          vault_folder: target?.vault_folder ?? null,
          folder_state: backup.folderAvailable() ? "ok" : "missing",
          folder_error: null,
          read_only: options.readOnly === true,
          last_backup_utc_ms: null,
        },
      });
    },
    vaultBackupAuto: ({ op_id, trigger, scope }) => {
      const report = JSON.stringify([trigger, scope?.story_id ?? null]);
      const earlier = backupReports.get(op_id);
      if (earlier !== undefined && earlier !== report)
        return rejectWith(appError("conflict.state"));
      backupReports.set(op_id, report);
      return Promise.resolve({
        // Báo màn chỉ để nhớ phạm vi, không xét nơi lưu (P-C47).
        no_destination:
          trigger !== "screen_changed" &&
          !backup.hasDestination() &&
          state.stories.length > 0,
      });
    },
    libShelfList: (req) =>
      libraryRead(() => {
        // Như lõi: gõ không dấu thì so bỏ dấu, gõ có dấu thì giữ dấu.
        const plain = (text: string) =>
          text.normalize("NFC").toLocaleLowerCase("vi");
        const filter = plain((req.title_filter ?? "").trim());
        const unaccented = foldVi(filter) === filter;
        const stories = state.stories
          .map(shelfStory)
          .filter(
            ({ title }) =>
              plain(title).includes(filter) ||
              (unaccented && foldVi(title).includes(filter)),
          );
        if (req.sort === "title_asc" || req.sort === "title_desc") {
          const direction = req.sort === "title_asc" ? 1 : -1;
          stories.sort(
            (left, right) =>
              direction * TITLE_COLLATOR.compare(left.title, right.title),
          );
        } else if (
          req.sort === "created_utc_ms" ||
          req.sort === "edited_utc_ms"
        ) {
          // Như lõi: Truyện chưa viết đứng sau mọi Truyện đã viết.
          const unwritten = new Set(
            req.sort === "edited_utc_ms"
              ? state.stories
                  .filter((item) => !lastWrite(item))
                  .map(({ story }) => story.story_id)
              : [],
          );
          const time = (story: ShelfStory) =>
            req.sort === "created_utc_ms"
              ? story.created_utc_ms
              : story.last_edited.utc_ms;
          stories.sort(
            (left, right) =>
              Number(unwritten.has(left.story_id)) -
                Number(unwritten.has(right.story_id)) ||
              time(right) - time(left) ||
              left.story_id.localeCompare(right.story_id),
          );
        }
        const offset = req.offset ?? 0;
        const end = offset + (req.limit ?? DEFAULT_SHELF_PAGE_SIZE);
        return {
          stories: stories.slice(offset, end),
          total_stories: stories.length,
          library_context_id: SAMPLE_WORKSPACE.library_context_id,
          library_id: SAMPLE_WORKSPACE.library_id,
        };
      }),
    libReviewList: (req) =>
      libraryRead(() =>
        reviewPage(
          [...(state.reviews ?? []), ...propositions.links.reviews()],
          req,
        ),
      ),
    libReviewResolve: (req) =>
      attempt(() => {
        if (options.readOnly) fail("vault.read_only");
        const item = state.reviews?.find((row) => row.item_id === req.item_id);
        if (!item) fail("notfound.object");
        if (item.state !== req.state) {
          if (item.state !== req.expected_state) fail("conflict.stale");
          const valid =
            item.state === "open"
              ? ["dismissed", "done"]
              : item.state === "done"
                ? ["open", "stale"]
                : item.state === "stale"
                  ? ["done"]
                  : ["open"];
          if (!valid.includes(req.state)) fail("input.invalid");
          item.state = req.state;
          item.resolved_utc_ms = ["open", "stale"].includes(req.state)
            ? null
            : Date.now();
          persist();
        }
        return { item: structuredClone(item) };
      }),
    libStoryGet: (req) =>
      libraryRead(() => {
        const found = findStory(req.story_id);
        return {
          story: found.story,
          context_id: found.context_id,
          volumes: found.volumes,
          chapter_count: state.chapters.filter(
            (chapter) => chapter.story_id === req.story_id,
          ).length,
          genre: found.genre,
          word_count: found.word_count,
        };
      }),
    libChapterList: (req) =>
      libraryRead(() => {
        const found = findStory(req.story_id);
        if (
          req.scope === "volume" &&
          !found.volumes.some((volume) => volume.volume_id === req.volume_id)
        ) {
          fail("notfound.object");
        }
        const chapters = state.chapters
          .filter(
            (chapter) =>
              chapter.archived !== true &&
              chapter.story_id === req.story_id &&
              (req.scope === "story" ||
                chapter.volume_id ===
                  (req.scope === "volume" ? req.volume_id : null)),
          )
          .sort((left, right) => left.sort_key.localeCompare(right.sort_key));
        return {
          chapters: chapters.map(toChapter),
          // Như lõi: chỉ có khi hỏi cả Truyện, đổi theo Quyển và thứ tự, không theo tên.
          stamp: req.scope === "story" ? sampleStamp(chapters) : null,
          first_chapter_no: settings.firstNumber(req.story_id),
        };
      }),
    libStoryCreate: (req) =>
      once<LibStoryCreateRes>(
        req.op_id,
        () => {
          const storyId = req.op_id as unknown as StoryId;
          const now = Date.now();
          state.stories.unshift({
            story: {
              story_id: storyId,
              title: "",
              description: null,
              cover_asset_id: null,
              created_utc_ms: now,
              updated_utc_ms: now,
            },
            context_id: crypto.randomUUID() as ContextId,
            volumes: [],
            genre: null,
            word_count: null,
          });
          tools.receive(storyId);
          settings.receive(storyId);
          return { story_id: storyId, reused: false };
        },
        () => {
          let newest: Story | undefined;
          for (const { story, volumes, genre, context_id } of state.stories) {
            if (
              story.title !== "" ||
              story.description !== null ||
              story.cover_asset_id !== null ||
              genre !== null ||
              volumes.length > 0 ||
              tools.touched({ kind: "story", id: story.story_id }) ||
              settings.touched(story.story_id) ||
              state.chapters.some(
                (entry) => entry.story_id === story.story_id,
              ) ||
              Object.values(state.docs).some(
                (doc) => doc.context_id === context_id,
              )
            )
              continue;
            // Truyện mẫu có cùng khóa thứ tự mặc định. Dùng ID làm khóa cuối khi hòa giờ.
            if (
              newest === undefined ||
              story.created_utc_ms > newest.created_utc_ms ||
              (story.created_utc_ms === newest.created_utc_ms &&
                story.story_id > newest.story_id)
            )
              newest = story;
          }
          if (newest) {
            tools.receive(newest.story_id);
            settings.receive(newest.story_id);
            return { story_id: newest.story_id, reused: true };
          }
        },
      ),
    libChapterCreate: (req) =>
      attempt(() => findStory(req.story_id)).then((found) => {
        const contextId = req.context_id ?? found.context_id;
        return once<LibChapterCreateRes>(
          req.op_id,
          () => {
            const before = chaptersOf(req.story_id);
            const position = before.length + 1;
            const chapterId = req.op_id as unknown as ChapterId;
            const docId = crypto.randomUUID() as DocId;
            const chapter: SampleChapter = {
              chapter_id: chapterId,
              story_id: req.story_id,
              volume_id: req.volume_id,
              title: "",
              kind_id: MAIN_CHAPTER_KIND,
              position_no: position,
              chapter_no: settings.firstNumber(req.story_id) - 1 + position,
              sort_key: sortKey(position),
              doc_id: docId,
            };
            state.chapters.push(chapter);
            // Không chọn Quyển thì luôn cuối mạch; Chương ngoài Quyển đã có không làm mốc.
            const at =
              req.volume_id === null
                ? before.length
                : volumeEnd(found.volumes, before, req.volume_id);
            const later = before.slice(at);
            const numbers = new Map(
              later.map((item) => [item, item.chapter_no]),
            );
            if (later.length > 0)
              placeChapters(req.story_id, [
                ...before.slice(0, at),
                chapter,
                ...later,
              ]);
            state.docs[docId] = {
              context_id: contextId,
              version_id: crypto.randomUUID(),
              revision_id: crypto.randomUUID(),
              content: { type: "doc", content: [{ type: "paragraph" }] },
              blank_history: true,
            };
            return {
              chapter_id: chapterId,
              doc_id: docId,
              reused: false,
              chapter_no: chapter.chapter_no,
              renumbered_count: later.filter(
                (item) =>
                  item.archived !== true &&
                  item.chapter_no !== numbers.get(item),
              ).length,
            };
          },
          () => {
            let last: SampleChapter | undefined;
            for (const item of state.chapters) {
              if (item.story_id !== req.story_id || item.archived === true)
                continue;
              // Có Quyển thì xét Chương cuối của chính Quyển đó, không thì Chương cuối của mạch.
              if (req.volume_id !== null && item.volume_id !== req.volume_id)
                continue;
              const doc =
                item.doc_id === null ? undefined : state.docs[item.doc_id];
              if ((doc?.context_id ?? found.context_id) !== contextId) continue;
              if (
                last === undefined ||
                item.sort_key > last.sort_key ||
                (item.sort_key === last.sort_key &&
                  item.chapter_id > last.chapter_id)
              )
                last = item;
            }
            if (
              last &&
              last.volume_id === req.volume_id &&
              last.title === "" &&
              last.kind_id === MAIN_CHAPTER_KIND &&
              last.doc_id !== null &&
              state.docs[last.doc_id]?.blank_history === true
            ) {
              return {
                chapter_id: last.chapter_id,
                doc_id: last.doc_id,
                reused: true,
                chapter_no: last.chapter_no,
                renumbered_count: 0,
              };
            }
          },
        );
      }),
    libStoryUpdate: (req) =>
      attempt(() => {
        const { story } = findStory(req.story_id);
        if (req.title !== undefined) story.title = checkedTitle(req.title);
        changeCover(story, req.cover);
        persist();
        return story;
      }),
    libVolumeUpdate: (req) =>
      attempt(() => {
        const volume = findStory(req.story_id).volumes.find(
          (item) => item.volume_id === req.volume_id,
        );
        if (!volume) fail("notfound.object");
        if (req.title !== undefined) volume.title = checkedTitle(req.title);
        changeCover(volume, req.cover);
        persist();
        return volume;
      }),
    libVolumeCreate: (req) =>
      attempt(() => {
        if (options.readOnly === true) fail("vault.read_only");
        return findStory(req.story_id);
      }).then(({ context_id }) =>
        once<LibVolumeCreateRes>(
          req.op_id,
          () => {
            const volume_id = req.op_id as unknown as VolumeId;
            findStory(req.story_id).volumes.push({
              volume_id,
              title: "",
              cover_asset_id: null,
            });
            return { volume_id, reused: false };
          },
          () => {
            const { volumes } = findStory(req.story_id);
            const blank = blankVolume(volumes, context_id);
            if (blank) return { volume_id: blank.volume_id, reused: true };
          },
        ),
      ),
    // Hai cách của lõi: lưu trữ cả Quyển, hoặc mặc định là Chương trong Quyển lên cấp Truyện; ở cách mặc định, còn
    // bản thảo thì từ chối.
    libVolumeDelete: (req) =>
      attempt(() => {
        if (options.readOnly === true) fail("vault.read_only");
      }).then(() =>
        once<LibVolumeDeleteRes>(req.op_id, () => {
          const found = findStory(req.story_id);
          const { volume_id } = req;
          if (!found.volumes.some((item) => item.volume_id === volume_id))
            fail("notfound.object");
          propositions.links.leaving(
            state.chapters
              .filter((chapter) => chapter.volume_id === volume_id)
              .map(({ chapter_id }) => chapter_id),
            req.hide_turns === true,
          );
          const { outcome } = removal.preview(volume_id) as Extract<
            VaultArchivePreviewRes,
            { item_kind: "volume" }
          >;
          if (req.mode === "archive" && outcome === "archive") {
            archive.rows = [
              ...archive.rows,
              ...(removal.remove(volume_id) ?? []),
            ];
            return { volume_id, archived: true };
          }
          if (draftsIn(found.context_id, volume_id).length > 0)
            fail("conflict.state");
          const index = found.volumes.findIndex(
            (item) => item.volume_id === volume_id,
          );
          const volume = found.volumes[index];
          if (volume && outcome === "delete_empty")
            (state.deletedVolumes ??= {})[req.op_id] = {
              story_id: req.story_id,
              volume,
              index,
            };
          found.volumes = found.volumes.filter(
            (item) => item.volume_id !== volume_id,
          );
          for (const chapter of state.chapters)
            if (chapter.volume_id === volume_id) chapter.volume_id = null;
          return { volume_id, archived: false };
        }),
      ),
    libVolumeMove: (req) =>
      attempt(() => {
        if (options.readOnly === true) fail("vault.read_only");
      }).then(() =>
        once<LibVolumeMoveRes>(req.op_id, () => {
          const story = findStory(req.story_id);
          const { volume_id, before_volume_id } = req;
          const known = (id: VolumeId) =>
            story.volumes.some((item) => item.volume_id === id);
          if (
            !known(volume_id) ||
            (before_volume_id !== null && !known(before_volume_id))
          )
            fail("notfound.object");
          if (
            before_volume_id === volume_id ||
            nextVolume(story.volumes, volume_id) === before_volume_id
          )
            fail("input.invalid");
          story.volumes = placedBefore(
            story.volumes,
            volume_id,
            before_volume_id,
          );
          return { volumes: story.volumes };
        }),
      ),
    libVolumeChaptersMove: (req) =>
      attempt(() => {
        if (options.readOnly === true) fail("vault.read_only");
        if (Object.hasOwn(state.ops, req.op_id)) return;
        const { volumes } = findStory(req.story_id);
        const order = keptChapters(req.story_id);
        if (sampleStamp(order) !== req.stamp) fail("conflict.stale");
        for (const id of [req.volume_id, req.before_volume_id])
          if (id !== null && !volumes.some((item) => item.volume_id === id))
            fail("notfound.object");
        if (!order.some((item) => item.volume_id === req.volume_id))
          failField("volume_id");
        if (
          req.before_volume_id === req.volume_id ||
          nextVolume(volumes, req.volume_id) === req.before_volume_id
        )
          fail("input.invalid");
      })
        .then(() =>
          once(req.op_id, () => {
            const story = findStory(req.story_id);
            const { volume_id, before_volume_id: to } = req;
            const old = withArchived(req.story_id);
            // Không Quyển nào khác có Chương thì lượt chỉ có Quyển, như lõi.
            const alone = !story.volumes.some(
              (volume) =>
                volume.volume_id !== volume_id &&
                old.some((item) => item.volume_id === volume.volume_id),
            );
            const group = alone
              ? []
              : old.filter((item) => item.volume_id === volume_id);
            const idsOf = (archived: boolean) =>
              group
                .filter((item) => (item.archived === true) === archived)
                .map(({ chapter_id }) => chapter_id);
            (state.gathers ??= {})[req.op_id] = {
              order: old.map((item) => item.chapter_id),
              from: idsOf(false).map((chapter_id) => ({
                chapter_id,
                volume_id,
              })),
              hidden: idsOf(true),
              created: null,
              placed: {
                volume_id,
                from: nextVolume(story.volumes, volume_id),
                to,
              },
            };
            const told = toldAfterVolumeMove(story.volumes, old, volume_id, to);
            for (const chapter of group) chapter.moved_by = req.op_id;
            keepArchivedOrder(req.story_id, told, idsOf(true), req.op_id);
            placeChapters(
              req.story_id,
              told.filter((item) => state.chapters.includes(item)),
            );
            story.volumes = placedBefore(story.volumes, volume_id, to);
            return {};
          }),
        )
        // Gửi lại thì trả thứ tự hiện có, như lõi.
        .then(() =>
          attempt(() => {
            const chapters = keptChapters(req.story_id);
            return {
              volumes: findStory(req.story_id).volumes,
              chapters: chapters.map(toChapter),
              stamp: sampleStamp(chapters),
            };
          }),
        ),
    // Bản mẫu chỉ hoàn tác lượt xóa Quyển trống.
    libVolumeDeleteUndo: (req) =>
      attempt(() => {
        if (options.readOnly === true) fail("vault.read_only");
      }).then(() =>
        once(req.op_id, () => {
          const deleted =
            state.deletedVolumes?.[req.undo_of_op_id] ?? fail("conflict.state");
          const { volumes } = findStory(deleted.story_id);
          const { volume_id } = deleted.volume;
          if (volumes.some((item) => item.volume_id === volume_id))
            fail("conflict.state");
          volumes.splice(deleted.index, 0, deleted.volume);
          return { volume_id };
        }),
      ),
    libChapterMove: (req) =>
      attempt(() => {
        if (options.readOnly === true) fail("vault.read_only");
      }).then(() =>
        once<LibChapterMoveRes>(req.op_id, () => {
          const { volumes } = findStory(req.story_id);
          if (
            req.volume_id !== null &&
            !volumes.some((item) => item.volume_id === req.volume_id)
          )
            fail("notfound.object");
          if (req.before_chapter_id === req.chapter_id) fail("input.invalid");
          const inStory = chaptersOf(req.story_id);
          const chapter = inStory.find(
            (item) => item.chapter_id === req.chapter_id,
          );
          if (!chapter) fail("notfound.object");
          const rest = inStory.filter((item) => item !== chapter);
          const next = rest.findIndex(
            (item) => item.chapter_id === req.before_chapter_id,
          );
          if (req.before_chapter_id !== null && next < 0)
            fail("notfound.object");
          rest.splice(next < 0 ? rest.length : next, 0, chapter);
          chapter.volume_id = req.volume_id;
          chapter.moved_by = req.op_id;
          placeChapters(req.story_id, rest);
          return { chapter_id: chapter.chapter_id };
        }),
      ),
    libChapterStagesGet: (req) =>
      libraryRead(() => {
        findStory(req.story_id);
        return {
          kinds: [...SAMPLE_KINDS],
          chapters: chaptersOf(req.story_id)
            .filter((item) => item.archived !== true)
            .map(({ chapter_id, doc_id }) => {
              const saved = labelledSave(
                doc_id === null ? undefined : state.docs[doc_id],
              );
              return {
                chapter_id,
                doc_id,
                language_tag: doc_id === null ? null : "vi",
                latest_revision_id: saved?.revision_id ?? null,
                latest_saved_utc_ms: saved?.saved_utc_ms ?? null,
                stages:
                  doc_id === null ? [] : marksOf(state.marks ?? [], chapter_id),
              };
            }),
        };
      }),
    libChaptersMove: (req) =>
      attempt(() => {
        if (options.readOnly === true) fail("vault.read_only");
      }).then(() =>
        once<LibChaptersMoveRes>(req.op_id, () => {
          const story = findStory(req.story_id);
          let order = chaptersOf(req.story_id);
          if (sampleStamp(order) !== req.stamp) fail("conflict.stale");
          let volume_id: VolumeId | null = null;
          let created: VolumeId | null = null;
          if (req.volume.kind === "existing") {
            const wanted = req.volume.volume_id;
            if (!story.volumes.some((item) => item.volume_id === wanted))
              fail("notfound.object");
            volume_id = wanted;
          } else if (req.volume.kind === "new") {
            const blank = blankVolume(story.volumes, story.context_id);
            if (!blank) {
              created = req.op_id as unknown as VolumeId;
              story.volumes.push({
                volume_id: created,
                title: "",
                cover_asset_id: null,
              });
            }
            volume_id = blank?.volume_id ?? created;
          }
          const before = order.map((item) => item.chapter_id);
          const from = req.moves.map(({ chapter_id, before_chapter_id }) => {
            const chapter =
              order.find((item) => item.chapter_id === chapter_id) ??
              fail("notfound.object");
            const rest = order.filter((item) => item !== chapter);
            const next = rest.findIndex(
              (item) => item.chapter_id === before_chapter_id,
            );
            rest.splice(next < 0 ? rest.length : next, 0, chapter);
            order = rest;
            const old = { chapter_id, volume_id: chapter.volume_id };
            chapter.volume_id = volume_id;
            chapter.moved_by = req.op_id;
            return old;
          });
          placeChapters(req.story_id, order);
          let placed: SampleGather["placed"] = null;
          if (req.volume.kind === "new" && volume_id !== null) {
            const old = nextVolume(story.volumes, volume_id);
            const to = volumeAfterGroup(story.volumes, volume_id, order);
            story.volumes = placedBefore(story.volumes, volume_id, to);
            if (created === null && old !== to)
              placed = { volume_id, from: old, to };
          }
          (state.gathers ??= {})[req.op_id] = {
            order: before,
            from,
            created,
            placed,
          };
          return { volume_id, volume_created: created !== null };
        }),
      ),
    libChapterSplitPreview: (req) =>
      attempt(() => {
        const { chapter, halves } = splitGround(req);
        const order = chaptersOf(chapter.story_id);
        const [first, second] = halves.texts;
        const doc = findDoc(req);
        return {
          chapter_id: chapter.chapter_id,
          first_words: countWords(first),
          second_words: countWords(second),
          renumbered_count: order
            .slice(order.indexOf(chapter) + 1)
            .filter((item) => item.kind_id === chapter.kind_id).length,
          counts: NO_COUNTS,
          versions_staying: listVersions(doc).versions.length - 1,
          published_staying: 0,
        };
      }),
    libChapterSplit: (req) =>
      attempt(() => {
        if (options.readOnly === true) fail("vault.read_only");
      }).then(() => {
        const old = state.splits?.[req.op_id];
        if (old)
          return samePoint(old.point, req)
            ? old.result
            : rejectWith(appError("conflict.state"));
        return once(req.op_id, () => {
          const { chapter, halves } = splitGround(req);
          const doc = findDoc(req);
          const before = doc.content;
          const second_doc_id = crypto.randomUUID() as DocId;
          const second_chapter_id = req.op_id as unknown as ChapterId;
          const { op_id, ...point } = req;
          const first_revision_id = saveVersion(
            doc,
            {
              expected_rev: req.expected_rev,
              content: halves.first,
              session_end: false,
            },
            fail,
          );
          labelSplit(doc, second_chapter_id, req.expected_rev);
          const second = {
            context_id: doc.context_id,
            version_id: crypto.randomUUID(),
            revision_id: crypto.randomUUID(),
            content: halves.second,
          };
          state.docs[second_doc_id] = second;
          const order = chaptersOf(chapter.story_id);
          order.splice(order.indexOf(chapter) + 1, 0, {
            ...chapter,
            chapter_id: second_chapter_id,
            title: "",
            doc_id: second_doc_id,
          });
          placeChapters(chapter.story_id, order);
          const result: LibChapterSplitRes = {
            first_chapter_id: chapter.chapter_id,
            first_doc_id: req.doc_id,
            first_revision_id,
            second_chapter_id,
            second_doc_id,
            second_revision_id: second.revision_id,
          };
          (state.splits ??= {})[op_id] = {
            point,
            result,
            order: order.map((item) => item.chapter_id),
            before,
          };
          return result;
        });
      }),
    libChapterSplitUndo: (req) =>
      attempt(() => {
        if (options.readOnly === true) fail("vault.read_only");
      }).then(() =>
        once(req.op_id, () => {
          const split =
            state.splits?.[req.split_op_id] ?? fail("conflict.state");
          const { result, order, before } = split;
          const first = state.docs[result.first_doc_id];
          const second = state.docs[result.second_doc_id];
          const chapter = state.chapters.find(
            (item) => item.chapter_id === result.first_chapter_id,
          );
          if (
            !first ||
            !chapter ||
            first.revision_id !== result.first_revision_id ||
            second?.revision_id !== result.second_revision_id ||
            keptChapters(chapter.story_id)
              .map((item) => item.chapter_id)
              .join() !== order.join()
          )
            return fail("conflict.state");
          const revision_id = saveVersion(
            first,
            {
              expected_rev: first.revision_id,
              content: before,
              session_end: false,
            },
            fail,
          );
          labelSplit(first, result.second_chapter_id, null);
          state.docs = Object.fromEntries(
            Object.entries(state.docs).filter(
              ([id]) => id !== result.second_doc_id,
            ),
          );
          state.splits = Object.fromEntries(
            Object.entries(state.splits ?? {}).filter(
              ([id]) => id !== req.split_op_id,
            ),
          );
          placeChapters(
            chapter.story_id,
            chaptersOf(chapter.story_id).filter(
              (item) => item.chapter_id !== result.second_chapter_id,
            ),
          );
          return {
            chapter_id: result.first_chapter_id,
            doc_id: result.first_doc_id,
            revision_id,
          };
        }),
      ),
    libChaptersMoveUndo: (req) =>
      attempt(() => {
        if (options.readOnly === true) fail("vault.read_only");
      }).then(() => {
        if (Object.hasOwn(state.ops, req.op_id))
          return once(req.op_id, () => ({}));
        const gather = state.gathers?.[req.move_op_id];
        const marked = state.chapters.filter(
          (item) => item.moved_by === req.move_op_id,
        );
        const moved = marked.filter(
          (item) =>
            gather?.hidden?.includes(item.chapter_id) !== true &&
            item.archived !== true,
        );
        const placedId = gather?.placed?.volume_id;
        const story = state.stories.find(
          (item) =>
            item.story.story_id === moved[0]?.story_id ||
            item.volumes.some((volume) => volume.volume_id === placedId),
        );
        if (
          !gather ||
          !story ||
          gather.undone === true ||
          moved.length !== gather.from.length
        )
          return rejectWith(appError("conflict.state"));
        return once(req.op_id, () => {
          const { story_id } = story.story;
          gather.undone = true;
          for (const { chapter_id, volume_id } of gather.from)
            for (const chapter of moved)
              if (chapter.chapter_id === chapter_id) {
                chapter.volume_id = volume_id;
                chapter.moved_by = req.op_id;
              }
          const all = withArchived(story_id);
          // Chương đi theo Quyển lúc ở Lưu trữ cũng về, trừ khi đã lấy lại rồi dời đi.
          const hidden = all.filter(
            (item) =>
              item.moved_by === req.move_op_id &&
              gather.hidden?.includes(item.chapter_id),
          );
          for (const chapter of hidden) chapter.moved_by = req.op_id;
          const from = [...gather.from, ...hidden];
          const told = ungathered(all, { ...gather, from });
          keepArchivedOrder(story_id, told, gather.hidden ?? [], req.op_id);
          placeChapters(
            story_id,
            told.filter((item) => state.chapters.includes(item)),
          );
          const { placed } = gather;
          if (
            placed &&
            nextVolume(story.volumes, placed.volume_id) === placed.to
          )
            story.volumes = placedBefore(
              story.volumes,
              placed.volume_id,
              placed.from,
            );
          story.volumes = story.volumes.filter(
            (volume) =>
              volume.volume_id !== gather.created ||
              volume.title !== "" ||
              volume.cover_asset_id !== null ||
              state.chapters.some(
                (item) => item.volume_id === volume.volume_id,
              ) ||
              draftsIn(story.context_id, volume.volume_id).length > 0,
          );
          return {};
        });
      }),
    libProgressConfirm: (req) =>
      attempt(() => {
        if (options.readOnly === true) fail("vault.read_only");
      }).then(() =>
        once(req.op_id, () => {
          if (
            !state.chapters.some((item) => item.chapter_id === req.chapter_id)
          )
            fail("notfound.object");
          const save = labelledSave(
            req.doc_id ? state.docs[req.doc_id] : undefined,
          );
          confirmMark(
            (state.marks ??= []),
            req,
            save?.revision_id === req.revision_id
              ? (save?.saved_utc_ms ?? null)
              : null,
          );
          return { progress_id: req.op_id };
        }),
      ),
    libProgressUndo: (req) =>
      attempt(() => {
        if (options.readOnly === true) fail("vault.read_only");
        const undone = undoMark((state.marks ??= []), req.progress_id);
        if (undone === null) fail("notfound.object");
        if (!undone) fail("conflict.state");
        persist();
        return {};
      }),
    libProgressConfirmManyPreview: (req) =>
      libraryRead(() => {
        const wrong = wrongBatchField(req);
        if (wrong !== null) failField(wrong);
        return { blocked: blockedChapters(req, batchChapter(req.context_id)) };
      }),
    libProgressConfirmMany: (req) =>
      attempt(() => {
        const wrong = wrongBatchField(req);
        if (wrong !== null) failField(wrong);
        if (options.readOnly === true) fail("vault.read_only");
        const marks = (state.marks ??= []);
        const { op_id, context_id, stage_code } = req;
        const used = marks.filter(
          (mark) => mark.batch_id === op_id || mark.progress_id === op_id,
        );
        if (used.length > 0) {
          const same =
            used.length === req.chapter_ids.length &&
            used.every(
              (mark) =>
                mark.batch_id === op_id &&
                mark.stage_code === stage_code &&
                req.chapter_ids.includes(mark.chapter_id),
            );
          return same ? { batch_id: op_id } : fail("conflict.state");
        }
        failFields(
          blockedChapters(req, batchChapter(context_id)).map((item) => ({
            field: item.chapter_id,
            reason_key: item.reason,
          })),
        );
        req.chapter_ids.forEach((chapter_id, index) => {
          const save = labelledSave(docOf(chapter_id));
          const doc_id = state.chapters.find(
            (item) => item.chapter_id === chapter_id,
          )?.doc_id;
          confirmMark(
            marks,
            {
              op_id: index === 0 ? op_id : (crypto.randomUUID() as OpId),
              context_id,
              chapter_id,
              language_tag: "vi",
              stage_code,
              ...(doc_id && save && { doc_id, revision_id: save.revision_id }),
            },
            save?.saved_utc_ms ?? null,
            op_id,
          );
        });
        persist();
        return { batch_id: op_id };
      }),
    libProgressConfirmManyUndo: ({ target_op_id }) =>
      attempt(() => {
        if (options.readOnly === true) fail("vault.read_only");
        const marks = (state.marks ??= []);
        const batch = marks.filter((mark) => mark.batch_id === target_op_id);
        if (batch.length === 0) fail("notfound.object");
        failFields(newerStages(marks, batch));
        undoBatch(marks, batch);
        persist();
        return {};
      }),
    libImageImport: (req) =>
      once<LibImageImportRes>(req.op_id, () => {
        if (options.images?.cancelPicker === true)
          return { status: "cancelled" };
        const image = importedImage(images, req.op_id, req.display_name);
        images.unshift(image);
        return { status: "imported", image, reused: false };
      }),
    libImageList: (req) => attempt(() => listImages(images, req)),
    libImageRead: (req) =>
      attempt(() =>
        drawImage(
          images.find((item) => item.asset_id === req.asset_id) ??
            fail("io.unreadable"),
        ),
      ),
    libChapterUpdate: (req) =>
      attempt(() => {
        const chapter = state.chapters.find(
          (item) =>
            item.chapter_id === req.chapter_id &&
            item.story_id === req.story_id,
        );
        if (!chapter) fail("notfound.object");
        if (req.title !== undefined) chapter.title = checkedTitle(req.title);
        persist();
        return toChapter(chapter);
      }),
    libDocPlaceGet: (req) => attempt(() => docPlace(req)),
    libDraftList: (req) =>
      libraryRead(() => {
        requireDraftHome(req.context_id, req.volume_id);
        const drafts = draftsIn(req.context_id, req.volume_id).map(
          ([docId, doc]) => ({
            doc_id: docId,
            title: doc.title ?? "",
            first_line: firstLine(doc.content),
            updated_utc_ms: doc.updated_utc_ms ?? 0,
          }),
        );
        drafts.sort(
          (left, right) =>
            right.updated_utc_ms - left.updated_utc_ms ||
            left.doc_id.localeCompare(right.doc_id),
        );
        const offset = req.offset ?? 0;
        // Trống thì một trang theo thiết lập, như lõi (P-E06).
        const end = offset + (req.limit ?? DEFAULT_SHELF_PAGE_SIZE);
        return { drafts: drafts.slice(offset, end), total: drafts.length };
      }),
    // Dời khỏi Thư viện: Doc giữ ID, chữ và điểm Viết tiếp, chỉ đổi ngữ cảnh và chỗ chứa.
    libDraftMove: (req) =>
      attempt(() => {
        if (options.readOnly === true) fail("vault.read_only");
      }).then(() =>
        once<LibDraftMoveRes>(req.op_id, () => {
          const from = { context_id: req.from_context_id, doc_id: req.doc_id };
          if (from.context_id !== SAMPLE_WORKSPACE.library_context_id)
            failField("from_context_id");
          const doc = findDoc(from);
          const { context_id } = findStory(req.story_id);
          requireDraftHome(context_id, req.volume_id);
          // Ý tưởng đi theo bản thảo; cảnh của Timeline thì chưa, như lõi (P-G75).
          if (
            timelineBook().scenes.some((scene) =>
              scene.parts?.some((part) => part.doc_id === req.doc_id),
            )
          )
            failField("m04_tl", "conflict.state", "in_use");
          const to = { context_id, doc_id: req.doc_id };
          doc.context_id = context_id;
          doc.draft = { volume_id: req.volume_id };
          draftEntered(req.doc_id, req.story_id);
          const point = state.doc_points[targetKey(from)];
          if (point) {
            delete state.doc_points[targetKey(from)];
            state.doc_points[targetKey(to)] = { ...point, target: to };
          }
          if (
            state.space_point &&
            targetKey(state.space_point.target) === targetKey(from)
          )
            state.space_point = { ...state.space_point, target: to };
          // Kho mẫu chưa có bản dịch của bản thảo nên không có bài nào đi cùng.
          return { context_id, translations_moved: 0 };
        }),
      ),
    // Vị trí như `placement_key` của lõi: sau Chương mốc, không có thì sau Chương cuối cùng chỗ, rồi cuối Truyện.
    libDraftToChapter: (req) =>
      attempt(() => {
        if (options.readOnly === true) fail("vault.read_only");
      }).then(() =>
        once<LibDraftToChapterRes>(req.op_id, () => {
          const place = docPlace(req);
          if (place.kind !== "draft") fail("conflict.state");
          if (place.story_id === null) failField("context_id");
          requireDraftHome(req.context_id, req.volume_id);
          const doc = findDoc(req);
          const storyId = place.story_id;
          const inStory = chaptersOf(storyId);
          const same = inStory.filter(
            (item) => item.volume_id === req.volume_id,
          );
          const previous =
            req.after_chapter_id === null
              ? (same.at(-1) ?? inStory.at(-1))
              : same.find((item) => item.chapter_id === req.after_chapter_id);
          if (req.after_chapter_id !== null && !previous)
            failField("after_chapter_id");
          const at =
            req.after_chapter_id === null && req.volume_id !== null
              ? volumeEnd(findStory(storyId).volumes, inStory, req.volume_id)
              : previous
                ? inStory.indexOf(previous) + 1
                : 0;
          const chapterId = req.op_id as unknown as ChapterId;
          inStory.splice(at, 0, {
            chapter_id: chapterId,
            story_id: storyId,
            volume_id: req.volume_id,
            title: place.title,
            kind_id: MAIN_CHAPTER_KIND,
            position_no: 0,
            chapter_no: 0,
            sort_key: "",
            doc_id: req.doc_id,
          });
          placeChapters(storyId, inStory);
          delete doc.draft;
          doc.title = "";
          return { chapter_id: chapterId };
        }),
      ),
    edDocCreate: (req) =>
      attempt(() => {
        if (options.readOnly === true) fail("vault.read_only");
        requireDraftHome(req.context_id, req.volume_id ?? null);
      }).then(() =>
        once<EdDocCreateRes>(
          req.op_id,
          () => {
            const docId = req.op_id as unknown as DocId;
            state.docs[docId] = {
              context_id: req.context_id,
              version_id: crypto.randomUUID(),
              revision_id: crypto.randomUUID(),
              content: { type: "doc", content: [{ type: "paragraph" }] },
              title: req.title,
              draft: { volume_id: req.volume_id ?? null },
              updated_utc_ms: Date.now(),
              blank_history: true,
            };
            return { doc_id: docId, reused: false };
          },
          () => {
            const blank = draftsIn(req.context_id, req.volume_id ?? null).find(
              ([, doc]) => doc.title === "" && doc.blank_history === true,
            );
            if (req.title === "" && blank)
              return { doc_id: blank[0], reused: true };
          },
        ),
      ),
    edDocRename: (req) =>
      attempt(() => {
        if (docPlace(req).kind !== "draft") failField("doc_id");
        const title = checkedTitle(req.title);
        const doc = findDoc(req);
        doc.title = title;
        doc.updated_utc_ms = Date.now();
        persist();
        return { title };
      }),
    edDocOpen: (req) =>
      attempt(() => {
        if (backup.chapterUnreadable()) fail("io.unreadable");
        const target = { context_id: req.context_id, doc_id: req.doc_id };
        const doc = findDoc(target);
        if (req.workspace_key !== null) requireInUse(target);
        if (req.is_main_pane) {
          const key = targetKey(target);
          const others = (state.recent ?? []).filter(
            (item) => targetKey(item.target) !== key,
          );
          const last_opened_utc_ms = Date.now();
          state.recent = [
            { target, last_opened_utc_ms, open_count: 1 },
            ...others,
          ];
          persist();
        }
        const saved = state.doc_points[targetKey(target)] ?? null;
        // Không gửi không gian thì mở bản đang viết. Có gửi thì mở bản chính, trừ lượt Viết tiếp về đúng bản của điểm.
        const tip =
          req.workspace_key === null
            ? doc
            : versionTip(
                doc,
                req.continue_writing ? (saved?.version_id ?? null) : null,
              );
        return {
          revision_id: tip.revision_id,
          version_id: tip.version_id,
          // Như adapter: chỉ khung chính nhận quyền sửa (P-B95).
          can_edit: options.readOnly !== true && req.is_main_pane,
          content: tip.content,
          resume: req.workspace_key === null ? null : pointOn(target, saved),
          resume_relocated: false,
          fallback: null,
          lost_version_id: null,
          language_tag: sampleHook()?.languages?.[target.doc_id] ?? "vi",
        };
      }),
    edDocSave: (req) => {
      // Gửi lại cùng `op_id` trả revision của lượt đầu, không tạo revision thứ hai (MHT-06).
      if (Object.hasOwn(state.ops, req.op_id)) {
        return once(req.op_id, () => ({ revision_id: "" }));
      }
      return attempt(() => {
        const doc = findDoc(req);
        const blank = doc.blank_history === true && blankDocument(req.content);
        const revision_id = saveVersion(
          doc,
          {
            expected_rev: req.expected_rev,
            content: req.content,
            session_end: req.save_kind === "session_end",
          },
          fail,
        );
        doc.blank_history = blank;
        doc.updated_utc_ms = Date.now();
        if (revision_id !== req.expected_rev) backup.markWritten();
        return { revision_id };
      }).then((res) => once(req.op_id, () => res));
    },
    verList: (req) => attempt(() => listVersions(findDoc(req))),
    verCreate: (req) =>
      versionWrite(req.op_id, () =>
        createSampleVersion(findDoc(req), req, fail),
      ),
    verSetMain: (req) =>
      versionWrite(req.op_id, () => setSampleMain(findDoc(req), req, fail)),
    verSetWorking: (req) =>
      versionWrite(req.op_id, () => setSampleWorking(findDoc(req), req, fail)),
    verCreateUndo: (req) =>
      versionWrite(req.op_id, () => undoSampleVersion(findDoc(req), req, fail)),
    verRename: (req) =>
      versionWrite(req.op_id, () =>
        renameSampleVersion(findDoc(req), req, fail),
      ),
    verRestore: (req) =>
      versionWrite(req.op_id, () => restoreSample(findDoc(req), req, fail)),
    verCompare: (req) =>
      attempt(() =>
        compareSample(
          findDoc(req),
          req.before_revision_id,
          req.after_revision_id,
          fail,
        ),
      ),
    verRevisionGet: (req) =>
      attempt(() => ({
        content: sampleRevision(findDoc(req), req.revision_id, fail),
      })),
    edLayoutGet: () =>
      Promise.resolve({
        vault_id: openVaultId(),
        layout: state.layouts?.[openVaultId()] ?? null,
      }),
    edLayoutSet: (req) =>
      once(req.op_id, () => {
        const saved =
          req.vault_id === openVaultId() &&
          new TextEncoder().encode(req.layout).length <=
            PARAMS.luu.bo_cuc_toi_da * 1024;
        if (saved)
          state.layouts = { ...state.layouts, [req.vault_id]: req.layout };
        return { saved };
      }),
    edResumeGet: (req) =>
      attempt(() => {
        const saved =
          req.scope.kind === "space"
            ? state.space_point
            : (state.doc_points[targetKey(req.scope.target)] ?? null);
        const recent = (state.recent ?? []).filter(
          ({ target }) => removal.holding(target.doc_id) === null,
        );
        if (saved === null) {
          return {
            point: null,
            reason: null,
            recent,
            resume_relocated: false,
            fallback: null,
            lost_version_id: null,
            lost_archive_item: null,
            point_source: null,
          };
        }
        const held = removal.holding(saved.target.doc_id);
        try {
          if (held) fail("notfound.archived");
          return {
            point: pointOn(saved.target, saved),
            reason: null,
            recent,
            resume_relocated: false,
            fallback: null,
            lost_version_id: null,
            lost_archive_item: null,
            point_source: "saved_point",
          };
        } catch (error) {
          return {
            point: null,
            reason: error as AppError,
            recent,
            resume_relocated: false,
            fallback: null,
            lost_version_id: null,
            lost_archive_item: held,
            point_source: null,
          };
        }
      }),
    edResumeSet: (req) =>
      versionWrite(req.op_id, () => {
        requireInUse(req.point.target);
        if (req.scope.kind === "space") state.space_point = req.point;
        else state.doc_points[targetKey(req.scope.target)] = req.point;
        return { point: req.point };
      }),
    cfgIncidentGet: () =>
      Promise.resolve({ reloaded: 0, previous_outcome: null }),
    cfgDiagMark: (req) =>
      once(req.op_id, () => {
        state.diagnostics.push(req);
        return { accepted: true };
      }),
    // Bản mẫu không có nhật ký: nhận dấu rồi bỏ (P-B14).
    cfgActivityMark: (req) => once(req.op_id, () => ({ accepted: true })),
    // Bản mẫu trả cấu hình hiệu lực theo mặc định `mix` của danh mục (P-C26).
    // Khi xem Thuật ngữ bản dịch thì hồ sơ lấy cùng một bộ với bảng thuật ngữ (P-E12).
    wikiProfileList: (req) =>
      options.terms
        ? terms.wikiProfileList(req)
        : libraryRead(() => wiki.list(req)),
    // Hồ sơ mẫu chưa gắn nguồn nào; bộ thử đặt sẵn qua `wikiSources`.
    // Hồ sơ của bảng thuật ngữ nằm ở bộ riêng, không có nguồn và không có lượt gộp.
    wikiCitationList: ({ profile_id }) =>
      libraryRead(() => {
        const id = options.terms
          ? profile_id
          : (wiki.get(profile_id) ?? fail("notfound.object")).id;
        return state.wikiSources?.[id] ?? { texts: [], ideas: [] };
      }),
    wikiMergeList: (req) =>
      options.terms
        ? libraryRead(() => ({ items: [] }))
        : wiki.commands.wikiMergeList(req),
    wikiProfileFind: (req) =>
      options.terms
        ? terms.wikiProfileFind(req)
        : wiki.commands.wikiProfileFind(req),
    wikiProfileSearch: wiki.commands.wikiProfileSearch,
    wikiProfileGet: (req) =>
      options.terms
        ? terms.wikiProfileGet(req)
        : libraryRead(
            () => wiki.get(req.profile_id) ?? fail("notfound.object"),
          ),
    cfgToolsGet: (req) => libraryRead(() => tools.get(req.target)),
    cfgToolsChange: (req) => attempt(() => tools.change(req)),
    cfgScopeGet: (req) =>
      libraryRead(() => {
        const { target } = req;
        if (
          target.kind === "library" &&
          target.id !== SAMPLE_WORKSPACE.library_id
        )
          fail("notfound.object");
        const { configuration } = tools.get(
          target.kind === "library" ? { kind: "library" } : target,
        );
        const source = { kind: "catalog" as const };
        const features = { ...configuration.features };
        if (!tools.touched(target))
          for (const key of opened) features[key] = { value: true, source };
        // Tính năng của phần nền không thuộc mô-đun nào nên Bộ công cụ không có.
        for (const key of ["lib.core", "ed.core", "ver.core", "search.all"])
          features[key] = { value: true, source };
        for (const key of ["lib.stat", "ed.multi", "ver.branch"])
          features[key] = { value: false, source };
        // Bản mẫu xem màn khi Wiki tắt (`?wiki=off`).
        if (options.wikiOff)
          for (const key of Object.keys(features))
            if (key.startsWith("wiki."))
              features[key] = { value: false, source };
        if (options.ideasOff) features["idea.quick"] = { value: false, source };
        if (options.timelineHidden)
          features["tl.lin"] = { value: false, source };
        return {
          ...configuration,
          features,
          settings: {
            ...configuration.settings,
            ...settings.all(storyOf(target)),
          },
        } satisfies CfgScopeGetRes;
      }),
    cfgScopeSet: (req) =>
      attempt(() => {
        const field = refusedField(req);
        if (field) failField(field);
        if (options.readOnly) fail("vault.read_only");
        return findStory(req.target.id as StoryId).story.story_id;
      }).then((storyId) =>
        once<CfgScopeSetRes>(req.op_id, () => {
          settings.set(storyId, req.key, req.value);
          if (req.key === FIRST_CHAPTER_KEY)
            placeChapters(storyId, chaptersOf(storyId));
          return settings.effective(storyId, req.key);
        }),
      ),
    vaultChapterMarkdownGet: (req) =>
      attempt(() => {
        const doc = findDoc({
          context_id: req.context_id,
          doc_id: req.doc_id,
        });
        // Như lõi: mốc nào còn đọc được cũng xuất được, kể cả bản chính khi đang viết bản khác.
        const content = sampleRevision(doc, req.revision_id, fail);
        const chapter = state.chapters.find(
          (item) => item.doc_id === req.doc_id,
        );
        const title = chapter?.title ?? doc.title ?? "";
        const body = sampleText(content);
        const markdown =
          body.length > 0 ? `# ${title}\n\n${body}\n` : `# ${title}\n`;
        return chapter
          ? {
              markdown,
              revision_id: req.revision_id,
              title,
              story_id: chapter.story_id,
              chapter_id: chapter.chapter_id,
              include_archived: Boolean(chapter.archived || doc.archived),
            }
          : {
              markdown,
              revision_id: req.revision_id,
              title,
            };
      }),
    vaultExport: async (req) => {
      const directory =
        req.directory === null ? await pickExportFolder() : req.directory;
      if (directory === null) return { status: "cancelled" as const };
      if (directory === "") return rejectWith(appError("input.invalid"));
      return once(req.op_id, () => {
        findStory(req.story_id);
        const scope = req.scope;
        const singleChapter = typeof scope === "object" && "Chapter" in scope;
        const fileNames = state.chapters
          .filter((chapter) => {
            if (chapter.story_id !== req.story_id) return false;
            if (scope === "Story") return true;
            return "Chapter" in scope
              ? chapter.chapter_id === scope.Chapter
              : chapter.volume_id === scope.Volume;
          })
          .filter(({ archived }) => archived !== true || req.include_archived)
          .sort((left, right) => left.sort_key.localeCompare(right.sort_key))
          .map(({ title }, index) => sampleExportFileName(title, index + 1));
        const [file_name] = fileNames;
        queueExport(
          req.op_id,
          fileNames,
          Boolean(options.exportConflict && !req.replace_existing),
          singleChapter && file_name !== undefined ? { file_name } : null,
        );
        return { status: "accepted" as const, job_id: req.op_id };
      });
    },
    vaultPackageExport: async (req) => {
      // Như lõi: hộp lưu chỉ mở một lần cho mỗi `op_id`; tệp đã có lúc hộp đóng thì hộp đã hỏi thay.
      if (req.path === null && !savePicks.has(req.op_id)) {
        const picked = await attempt(() =>
          samplePackageName(findStory(req.story_id).story.title),
        ).then(pickSaveFile);
        savePicks.set(
          req.op_id,
          picked === null
            ? null
            : { path: picked, existed: savedPackages.has(picked) },
        );
      }
      const target =
        req.path === null
          ? savePicks.get(req.op_id)
          : { path: req.path, existed: req.replace_existing };
      if (!target) return { status: "cancelled" as const };
      const { path, existed } = target;
      return once(req.op_id, () => {
        findStory(req.story_id);
        const file_name = path.slice(path.lastIndexOf("\\") + 1);
        queueExport(
          req.op_id,
          [file_name],
          !existed &&
            (options.exportConflict === true || savedPackages.has(path)),
          { file_name, size_bytes: SAMPLE_PACKAGE_BYTES },
          path,
        );
        return { status: "accepted" as const, job_id: req.op_id, path };
      });
    },
    vaultJobFolderShow: (req) =>
      attempt(() => {
        const job = exportJobs.get(req.job_id);
        if (!job) fail("notfound.object");
        if (!job.exports || job.phase !== "done") fail("conflict.state");
        return {};
      }),
    vaultImportPreview: (req) =>
      attempt(() =>
        sampleImportPreview(req, state.stories[0]?.story, state.chapters),
      ),
    vaultImport: (req) =>
      attempt(() => {
        if (options.readOnly) fail("vault.read_only");
        const job = exportJobs.get(req.op_id);
        // Cùng `op_id` sau khi hủy thì làm tiếp phần còn lại, như lõi.
        if (job?.phase === "cancelled") {
          job.phase = "queued";
          job.error = null;
        }
        if (!job)
          exportJobs.set(req.op_id, {
            phase: "queued",
            item_count: 0,
            receipt: null,
            error: null,
            polls: 0,
            conflict: false,
            doneReceipt: null,
            packagePath: null,
            exports: false,
            fileNames: Array.from({ length: SAMPLE_IMPORT_SIZE }, () => ""),
          });
        return { status: "accepted" as const, job_id: req.op_id };
      }),
    vaultJobStatus: (req) =>
      attempt(() => {
        const job = exportJobs.get(req.job_id);
        if (!job) fail("notfound.object");
        if (job.phase === "queued" || job.phase === "running") {
          job.polls += 1;
          if (job.conflict) {
            job.phase = "failed";
            job.error = {
              code: ERROR_CODE["conflict.state"],
              retry: ERROR_RETRY["conflict.state"],
              detail: "Export paths are occupied",
              fields: job.fileNames.map((field) => ({
                field,
                reason_key: "exists",
              })),
            };
          } else {
            // Lượt hỏi đầu thấy việc vừa chạy, mỗi lượt sau thêm một lô.
            job.item_count = Math.min(
              (job.polls - 1) * SAMPLE_EXPORT_BATCH,
              job.fileNames.length,
            );
            const done =
              job.polls > 1 && job.item_count === job.fileNames.length;
            job.phase = done ? "done" : "running";
            if (done) {
              job.receipt = job.doneReceipt;
              if (job.packagePath !== null) savedPackages.add(job.packagePath);
            }
          }
        }
        return {
          phase: job.phase,
          item_count: job.item_count,
          receipt: job.receipt,
          error: job.error,
        };
      }),
    vaultJobCancel: (req) =>
      attempt(() => {
        const job = exportJobs.get(req.job_id);
        if (!job) fail("notfound.object");
        if (job.phase === "queued" || job.phase === "running") {
          job.phase = "cancelled";
          job.error = appError("op.cancelled");
          return { cancelled: true };
        }
        return { cancelled: false };
      }),
  };
  return {
    ...wrapSampleCommands(commands),
    cfgLocalSet,
    backup: { ...backup, commands: wrapSampleCommands(backup.commands) },
    pickExportFolder,
  };
}

export function wrapSampleCommands<Commands extends object>(
  commands: Commands,
): Commands {
  // Yêu cầu qua IPC thật được tuần tự hóa JSON; bản mẫu nhận bản sao giống vậy, không giữ tham chiếu của
  // giao diện (kể cả proxy trạng thái của Svelte).
  const viaJson = Object.fromEntries(
    Object.entries(commands).map(([name, command]) => [
      name,
      (req: unknown) =>
        viaHook(name, JSON.parse(JSON.stringify(req)) as unknown, (copy) =>
          (command as (req: unknown) => Promise<unknown>)(copy),
        ),
    ]),
  );
  return viaJson as unknown as Commands;
}
