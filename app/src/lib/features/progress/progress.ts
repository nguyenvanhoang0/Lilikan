// Quy tắc của màn Tiến độ (phiếu P-B73): nhãn của Chương, lần đăng gần nhất, kho sẵn sàng, bộ lọc và ngày đăng.
// Không giữ trạng thái và không có chữ giao diện.

import type { EditedSince } from "../../types/gen/EditedSince";

export type StageCode =
  "planned" | "writing" | "draft_done" | "edited" | "ready" | "published";
export type RecordKind = "publish" | "unpublish" | "republish";
export type ProgressTab = "chapters" | "stock" | "records";
export type ProgressGrouping = "volume" | "stage";

export interface SavedRevision {
  readonly revision_id: string;
  readonly pickable?: boolean;
  readonly version_no: number;
}

export interface SessionSave {
  readonly revision_id: string;
  readonly version_no: number;
  readonly saved_utc_ms: number;
}

export interface ProgressVolume {
  readonly volume_id: string;
  readonly title: string;
}

export interface ProgressChapter {
  readonly chapter_id: string;
  readonly chapter_no: number | null;
  readonly title: string;
  readonly volume_id: string | null;
  // Mốc đã xác nhận trước khi tính Sẵn sàng đăng và Đã đăng.
  readonly doc_id?: string | null;
  readonly stage: null | Exclude<StageCode, "ready" | "published">;
  // Các bản đã lưu, cũ trước mới sau.
  readonly revisions: readonly SavedRevision[];
  // Bản lưu cuối mỗi buổi viết, mới trước cũ sau.
  readonly saves?: readonly SessionSave[];
}

export interface PublishTarget {
  readonly target_id: string;
  readonly name: string;
  readonly is_default: boolean;
}

// Mỗi Chương có tối đa một mốc Sẵn sàng đăng trong một nhánh, một ngôn ngữ; xác nhận lại thì thay mốc cũ.
export interface Readiness {
  readonly progress_id: string;
  readonly chapter_id: string;
  readonly target_id: string;
  readonly revision_id: string;
  // Chương đã đăng ở đích này nên mốc chờ là bản cập nhật. Thiếu thì suy từ lần đăng (việc chưa gửi, màn mẫu).
  readonly is_update?: boolean;
}

// Mốc đặt lúc Đăng kỳ tắt nên không có đích. Đăng kỳ bật lại thì chỉ thu hồi được, không đặt mới (P-M62).
export interface UntargetedMark {
  readonly progress_id: string;
  readonly chapter_id: string;
  readonly stage: "ready" | "published";
  readonly revision_id: string;
}

export interface PublicationRecord {
  readonly publication_id: string;
  readonly chapter_id: string;
  readonly target_id: string;
  readonly language_tag: string;
  readonly record_kind: RecordKind;
  readonly replaces_publication_id: string | null;
  readonly local_day?: number;
  readonly tz_offset_min?: number;
  readonly recorded_utc_ms?: number;
  // Dãy và số của Chương lúc ghi (P-G88): `main` hoặc mã loại Chương. Vắng khi không biết.
  readonly recorded_series?: string;
  readonly recorded_chapter_no?: number;
  readonly recorded_series_name?: string;
  readonly published_utc_ms: number;
  readonly published_link: string | null;
  // `null` là lần đăng chưa gắn bản, hoặc lần gỡ.
  readonly revision_id: string | null;
  // Có mặt khi Chương đang ở Lưu trữ, nên `chapters` không có Chương đó.
  readonly archived_chapter?: {
    readonly title: string;
    readonly chapter_no: number | null;
    readonly version_no: number | null;
  };
}

// Một bản đã lưu cần mở ở khung chỉ đọc của Soạn thảo (phiếu P-F46).
export interface SavedText {
  readonly doc_id: string;
  readonly revision_id: string;
  readonly version_no: number;
  // Có khi mở từ một lần đăng.
  readonly published_utc_ms?: number;
}

// Một Chương ở một nơi đăng, do lõi so bản đang viết với bản đã đăng và bản đã xác nhận. `target_id` trống là mốc
// không đích, hoặc Đăng kỳ đang tắt.
export interface ChapterTarget {
  readonly chapter_id: string;
  readonly target_id: string | null;
  readonly edited_after_published: EditedSince;
  readonly edited_after_ready: EditedSince;
  readonly ready_saved_utc_ms?: number;
}

export interface ProgressData {
  readonly connected?: boolean;
  readonly story_title: string;
  // Ngôn ngữ mặc định của Truyện: nhãn chỉ xét lần đăng ở ngôn ngữ này.
  readonly language_tag: string;
  readonly enabled_stages: readonly StageCode[];
  readonly volumes: readonly ProgressVolume[];
  // Theo thứ tự kể.
  readonly chapters: readonly ProgressChapter[];
  readonly targets: readonly PublishTarget[];
  readonly readiness: readonly Readiness[];
  readonly untargeted: readonly UntargetedMark[];
  // Theo thứ tự ghi.
  readonly records: readonly PublicationRecord[];
  // Màn mẫu không có.
  readonly chapter_targets?: readonly ChapterTarget[];
}

// Việc ghi chờ gửi. ID do màn tạo, để gửi lại cùng một việc không thành hai hàng.
export type ProgressAction =
  | { readonly kind: "record"; readonly record: PublicationRecord }
  | {
      readonly kind: "bind";
      readonly chapter_id: string;
      readonly publication_id: string;
      readonly revision_id: string;
    }
  | {
      // Sửa ngày, liên kết, bản của lần đã ghi. `date`, `revision_id` thiếu là giữ nguyên; `revision_id: null` là
      // chưa rõ bản.
      readonly kind: "update";
      readonly chapter_id: string;
      readonly publication_id: string;
      readonly date?: {
        readonly published_utc_ms: number;
        readonly tz_offset_min: number;
      };
      readonly published_link: string | null;
      readonly revision_id?: string | null;
    }
  | {
      // Bỏ lần ghi nhầm, không phải gỡ bài đã đăng.
      readonly kind: "void";
      readonly chapter_id: string;
      readonly publication_id: string;
    }
  | {
      // Cả lượt vào một nơi, ghi hết hoặc không ghi gì. ID của từng lần ở đây chỉ dùng tới lúc lõi đặt ID thật.
      readonly kind: "record_many";
      readonly batch_id: string;
      readonly records: readonly PublicationRecord[];
    }
  | {
      // Hoàn tác cả lượt đã ghi.
      readonly kind: "void_many";
      readonly batch_id: string;
      readonly records: readonly PublicationRecord[];
    }
  | { readonly kind: "confirm"; readonly readiness: Readiness }
  | {
      // `revoke`: mốc sẵn sàng có đích (`pub_readiness_revoke`). `revoke_untargeted`: mốc không đích
      // (`lib_progress_revoke`).
      readonly kind: "revoke" | "revoke_untargeted";
      readonly chapter_id: string;
      readonly progress_id: string;
    };

export interface ProgressFilter {
  // `ALL`, hoặc `EDITED`: chỉ các Chương đã sửa sau khi đăng. Chỉ có ở Theo Chương.
  readonly status: string;
  // `ALL` hoặc mã.
  readonly target: string;
}

export const ALL = "all";
export const EDITED = "edited";
// Mã nhóm của các Chương ngoài Quyển.
export const NO_VOLUME = "none";
export const NO_FILTER: ProgressFilter = { status: ALL, target: ALL };

// Mặc định của `lib.page_size` (danh_muc_ma.toml); A26 «Nhiều dữ liệu» cũng ghi 24 mục một trang.
export const PAGE_SIZE = 24;

const STAGE_AXES: readonly (readonly StageCode[])[] = [
  ["planned", "writing"],
  ["draft_done", "edited", "ready", "published"],
];

export const STAGES: readonly StageCode[] = STAGE_AXES.flat();

// Nhãn bị tắt thì lấy nhãn bật gần nhất phía trước trong cùng trục; không có thì để trống.
export function shownStage(
  stage: StageCode | null,
  enabled: readonly StageCode[],
): StageCode | null {
  if (!stage) return null;
  const axis = STAGE_AXES.find((codes) => codes.includes(stage)) ?? [];
  return (
    axis
      .slice(0, axis.indexOf(stage) + 1)
      .findLast((code) => enabled.includes(code)) ?? null
  );
}

export function chaptersOfAction(action: ProgressAction): string[] {
  switch (action.kind) {
    case "record":
      return [action.record.chapter_id];
    case "record_many":
    case "void_many":
      return action.records.map((item) => item.chapter_id);
    case "confirm":
      return [action.readiness.chapter_id];
    default:
      return [action.chapter_id];
  }
}

const sameRecord = (a: PublicationRecord, b: PublicationRecord): boolean =>
  a.chapter_id === b.chapter_id &&
  a.target_id === b.target_id &&
  a.language_tag === b.language_tag &&
  a.record_kind === b.record_kind &&
  a.published_utc_ms === b.published_utc_ms &&
  a.published_link === b.published_link &&
  a.revision_id === b.revision_id;

// Lần ghi của lượt không còn đúng như lúc ghi: đã sửa, đã bỏ, hoặc đã có lần gỡ hay đăng lại trỏ tới. Lõi tự đặt ID
// cho từng lần trong lượt nên so theo giá trị.
export function changedSince(
  records: readonly PublicationRecord[],
  written: readonly PublicationRecord[],
): PublicationRecord[] {
  const replaced = new Set(records.map((item) => item.replaces_publication_id));
  return written.filter(
    (item) =>
      !records.some(
        (now) => sameRecord(now, item) && !replaced.has(now.publication_id),
      ),
  );
}

// Lần đăng hay mốc sẵn sàng vừa đổi mà chưa gửi thì cờ của bản cũ không còn nói đúng: bỏ dấu tới lượt đọc kế.
function forget(
  data: ProgressData,
  flag: "edited_after_published" | "edited_after_ready",
  places: readonly {
    readonly chapter_id: string;
    readonly target_id: string;
  }[],
): Pick<ProgressData, "chapter_targets"> {
  if (!data.chapter_targets) return {};
  return {
    chapter_targets: data.chapter_targets.map((item) =>
      places.some(
        (place) =>
          place.chapter_id === item.chapter_id &&
          (item.target_id === null || place.target_id === item.target_id),
      )
        ? { ...item, [flag]: "no" }
        : item,
    ),
  };
}

const recordsOf = (data: ProgressData, publicationId: string) =>
  data.records.filter((item) => item.publication_id === publicationId);

// Áp một việc ghi lên dữ liệu. Áp lại việc đã có thì không đổi gì thêm.
export function applyAction(
  data: ProgressData,
  action: ProgressAction,
): ProgressData {
  switch (action.kind) {
    case "record": {
      const { record } = action;
      if (
        data.records.some(
          (item) => item.publication_id === record.publication_id,
        )
      )
        return data;
      const next = { ...data, records: [...data.records, record] };
      // Ghi bù một lần cũ hơn lần gần nhất thì tình trạng ở đích không đổi.
      if (latestRecord(next, record.chapter_id, record.target_id) !== record)
        return next;
      return {
        ...next,
        ...forget(data, "edited_after_published", [record]),
        // Đã đăng ở đích nào thì mốc sẵn sàng cho đích đó hết việc.
        readiness: data.readiness.filter(
          (item) =>
            item.chapter_id !== record.chapter_id ||
            item.target_id !== record.target_id,
        ),
      };
    }
    case "record_many":
      return action.records.reduce(
        (next, record) => applyAction(next, { kind: "record", record }),
        data,
      );
    case "void_many":
      return {
        ...data,
        ...forget(data, "edited_after_published", action.records),
        records: data.records.filter(
          (item) =>
            changedSince([item], action.records).length ===
            action.records.length,
        ),
      };
    case "bind":
      return {
        ...data,
        ...forget(
          data,
          "edited_after_published",
          recordsOf(data, action.publication_id),
        ),
        records: data.records.map((item) =>
          item.publication_id === action.publication_id
            ? { ...item, revision_id: action.revision_id }
            : item,
        ),
      };
    case "update": {
      const { date, revision_id } = action;
      return {
        ...data,
        // Chỉ sửa liên kết thì bản đem so vẫn thế.
        ...((date || revision_id !== undefined) &&
          forget(
            data,
            "edited_after_published",
            recordsOf(data, action.publication_id),
          )),
        records: data.records.map((item) =>
          item.publication_id === action.publication_id
            ? {
                ...item,
                published_link: action.published_link,
                ...(date && {
                  ...date,
                  local_day: localDay(
                    date.published_utc_ms,
                    date.tz_offset_min,
                  ),
                }),
                ...(revision_id !== undefined && { revision_id }),
              }
            : item,
        ),
      };
    }
    case "void":
      return {
        ...data,
        ...forget(
          data,
          "edited_after_published",
          recordsOf(data, action.publication_id),
        ),
        records: data.records.filter(
          (item) => item.publication_id !== action.publication_id,
        ),
      };
    case "confirm":
      return {
        ...data,
        ...forget(data, "edited_after_ready", [action.readiness]),
        readiness: [
          ...data.readiness.filter(
            (item) => item.chapter_id !== action.readiness.chapter_id,
          ),
          action.readiness,
        ],
        untargeted: data.untargeted.filter(
          (item) =>
            item.chapter_id !== action.readiness.chapter_id ||
            item.stage !== "ready",
        ),
      };
    case "revoke":
      return {
        ...data,
        readiness: data.readiness.filter(
          (item) => item.progress_id !== action.progress_id,
        ),
      };
    case "revoke_untargeted":
      return {
        ...data,
        untargeted: data.untargeted.filter(
          (item) => item.progress_id !== action.progress_id,
        ),
      };
  }
}

// Mới trước cũ sau; cùng thời điểm thì lần ghi sau đứng trước.
export function localDay(
  ms: number,
  offset = -new Date(ms).getTimezoneOffset(),
) {
  return Math.floor((ms + offset * 60000) / 86400000);
}
const dayOf = (record: PublicationRecord): number =>
  record.local_day ?? localDay(record.published_utc_ms);

export function newestFirst(
  records: readonly PublicationRecord[],
): PublicationRecord[] {
  return records.toReversed().toSorted((a, b) => dayOf(b) - dayOf(a));
}

export function canConfirm(
  data: ProgressData,
  chapterId: string,
  revisionId: string,
) {
  if (!data.connected) return true;
  const target = data.targets.find((t) => t.is_default);
  if (!target) return false;
  const live = latestRecord(data, chapterId, target.target_id);
  return (
    !live || live.record_kind === "unpublish" || live.revision_id !== revisionId
  );
}

export function latestRecord(
  data: ProgressData,
  chapterId: string,
  targetId: string,
  until = Infinity,
): PublicationRecord | null {
  return (
    newestFirst(
      data.records.filter(
        (item) =>
          item.chapter_id === chapterId &&
          item.target_id === targetId &&
          item.language_tag === data.language_tag &&
          item.published_utc_ms <= until,
      ),
    )[0] ?? null
  );
}

// Mốc không đích còn hiệu lực của Chương, Đã đăng trước Sẵn sàng đăng. Như lõi, Chương đã có lần đăng ở ngôn ngữ
// này thì mốc Đã đăng không đích không còn được tính và không thu hồi được.
export function untargetedMark(
  data: ProgressData,
  chapterId: string,
): UntargetedMark | null {
  const marks = data.untargeted.filter((item) => item.chapter_id === chapterId);
  const recorded = data.records.some(
    (item) =>
      item.chapter_id === chapterId && item.language_tag === data.language_tag,
  );
  return (
    (recorded ? undefined : marks.find((item) => item.stage === "published")) ??
    marks.find((item) => item.stage === "ready") ??
    null
  );
}

export interface ChapterStatus {
  readonly stage: StageCode | null;
  // Lần đăng còn hiệu lực gần nhất trong các đích đang xét.
  readonly live: PublicationRecord | null;
  readonly ready: Readiness | null;
  // Mốc không đích quyết định nhãn đang hiện; có lần đăng hay mốc có đích thì bỏ trống.
  readonly untargeted: UntargetedMark | null;
}

// Lần đăng còn hiệu lực gần nhất trong các đích đang xét.
export function liveRecord(
  data: ProgressData,
  chapterId: string,
  target: string,
): PublicationRecord | null {
  return (
    newestFirst(
      data.targets.flatMap(({ target_id }) => {
        if (target !== ALL && target !== target_id) return [];
        const latest = latestRecord(data, chapterId, target_id);
        return latest && latest.record_kind !== "unpublish" ? [latest] : [];
      }),
    )[0] ?? null
  );
}

// `target` là `ALL` thì Đã đăng khi ít nhất một đích còn đăng.
export function chapterStatus(
  data: ProgressData,
  chapter: ProgressChapter,
  target: string,
): ChapterStatus {
  const inScope = (id: string) => target === ALL || target === id;
  const live = liveRecord(data, chapter.chapter_id, target);
  const ready =
    data.readiness.find(
      (item) =>
        item.chapter_id === chapter.chapter_id && inScope(item.target_id),
    ) ?? null;
  const mark = untargetedMark(data, chapter.chapter_id);
  // Lõi tính mốc Đã đăng không đích ở mọi đích, còn mốc Sẵn sàng đăng không đích thì không thuộc đích nào.
  const untargeted =
    !live &&
    (mark?.stage === "published" ||
      (mark?.stage === "ready" && !ready && target === ALL))
      ? mark
      : null;
  return {
    stage: live
      ? "published"
      : (untargeted?.stage ?? (ready ? "ready" : chapter.stage)),
    live,
    ready,
    untargeted,
  };
}

// Cờ của Chương ở một nơi đăng. Đăng kỳ tắt thì lõi gộp mọi nơi vào cặp không đích.
function chapterTarget(
  data: ProgressData,
  chapterId: string,
  targetId: string | null,
): ChapterTarget | undefined {
  const own = data.chapter_targets?.filter(
    (item) => item.chapter_id === chapterId,
  );
  return (
    own?.find((item) => item.target_id === targetId) ??
    own?.find((item) => item.target_id === null)
  );
}

// Chữ đang viết có khác bản đã đăng gần nhất không; chưa đăng thì `no`.
export function editedAfterPublished(
  data: ProgressData,
  chapterId: string,
  { live, untargeted }: Pick<ChapterStatus, "live" | "untargeted">,
): EditedSince {
  if (!live && untargeted?.stage !== "published") return "no";
  return (
    chapterTarget(data, chapterId, live?.target_id ?? null)
      ?.edited_after_published ?? "no"
  );
}

// Chữ đang viết có khác bản đã xác nhận sẵn sàng không, và giờ lưu của bản đó.
export function readyTarget(
  data: ProgressData,
  ready: Readiness,
): ChapterTarget | undefined {
  return chapterTarget(data, ready.chapter_id, ready.target_id);
}

// Nhãn đang viết và dấu «Đã đăng», «Sẵn sàng đăng» đứng cạnh nhãn.
export interface ChapterLabels {
  readonly label: StageCode | null;
  readonly mark: "ready" | "published" | null;
}

export function chapterLabels(
  data: ProgressData,
  chapter: ProgressChapter,
  target: string,
): ChapterLabels {
  const enabled = data.enabled_stages;
  const { stage } = chapterStatus(data, chapter, target);
  const mark =
    (stage === "ready" || stage === "published") && enabled.includes(stage)
      ? stage
      : null;
  // Chưa đặt nhãn mà đã có dấu thì dấu nói đủ; còn lại theo cùng luật với `currentStage` của trang Quyển.
  const working =
    chapter.stage ??
    (mark
      ? null
      : chapter.revisions.some((item) => item.pickable !== false)
        ? "writing"
        : "planned");
  return { label: shownStage(working, enabled), mark };
}

// Chương đang còn đăng ở đích này mà ghi thêm vào ngày `utcMs` thì lần mới là bản cập nhật của lần trả về.
export function updatedRecord(
  data: ProgressData,
  chapterId: string,
  targetId: string,
  utcMs: number,
): PublicationRecord | null {
  const latest = latestRecord(data, chapterId, targetId);
  return latest &&
    latest.record_kind !== "unpublish" &&
    dayOf(latest) <= localDay(utcMs)
    ? latest
    : null;
}

// Lần đăng từ thứ hai trở đi tại cùng nơi, không tính lần đăng lại sau khi gỡ.
export function isUpdateRecord(
  data: ProgressData,
  record: PublicationRecord,
): boolean {
  if (record.record_kind !== "publish") return false;
  const same = newestFirst(
    data.records.filter(
      (item) =>
        item.chapter_id === record.chapter_id &&
        item.target_id === record.target_id &&
        item.language_tag === record.language_tag,
    ),
  );
  const before = same[same.indexOf(record) + 1];
  return before !== undefined && before.record_kind !== "unpublish";
}

// Đăng ở đích mà lần liền trước thời điểm đó là gỡ thì là đăng lại, và giữ liên hệ tới lần gỡ.
export function nextRecordKind(
  data: ProgressData,
  chapterId: string,
  targetId: string,
  utcMs: number,
): Pick<PublicationRecord, "record_kind" | "replaces_publication_id"> {
  const latest = latestRecord(data, chapterId, targetId, utcMs);
  return latest?.record_kind === "unpublish"
    ? {
        record_kind: "republish",
        replaces_publication_id: latest.publication_id,
      }
    : { record_kind: "publish", replaces_publication_id: null };
}

export function versionNo(
  chapter: ProgressChapter,
  revisionId: string | null,
): number | null {
  const known = (item: { readonly revision_id: string }) =>
    item.revision_id === revisionId;
  return (
    (chapter.revisions.find(known) ?? chapter.saves?.find(known))?.version_no ??
    null
  );
}

// Bản của một lần đăng; lần gỡ lấy bản của lần bị gỡ.
export function recordRevision(
  data: ProgressData,
  record: PublicationRecord,
): string | null {
  if (record.record_kind !== "unpublish") return record.revision_id;
  return (
    data.records.find(
      (item) => item.publication_id === record.replaces_publication_id,
    )?.revision_id ?? null
  );
}

// Bản mở lại được: Chương còn trong mạch và mốc là của chính Chương ở ngôn ngữ đang xem. Khác thì `null`, không đoán bản.
export function savedText(
  chapter: ProgressChapter,
  revisionId: string | null,
  published?: number,
): SavedText | null {
  const number = versionNo(chapter, revisionId);
  return revisionId !== null && number !== null && chapter.doc_id
    ? {
        doc_id: chapter.doc_id,
        revision_id: revisionId,
        version_no: number,
        ...(published !== undefined && { published_utc_ms: published }),
      }
    : null;
}

// Lọc «Đã sửa sau khi đăng» ở Theo Chương. Chưa biết đã sửa hay chưa thì không nằm trong lọc.
export function chapterMatches(
  data: ProgressData,
  chapter: ProgressChapter,
  filter: ProgressFilter,
): boolean {
  if (filter.status !== EDITED) return true;
  const status = chapterStatus(data, chapter, filter.target);
  return editedAfterPublished(data, chapter.chapter_id, status) === "yes";
}

// Câu đếm ở đầu trang (phiếu P-F57 phần 2; đặc tả 09, ca 60/48/32/16).
// `stock` là Chương chờ đăng lần đầu, không gồm bản cập nhật của Chương đã đăng.
export const LEVELS = ["draft_done", "edited", "published", "stock"] as const;
export type LevelCounts = Record<(typeof LEVELS)[number] | "archived", number>;

// Đếm từ mức đó trở lên, theo mức cao hơn giữa nhãn hiện hành và lần đăng. Chương đặt lại «Đang viết» hay «Dự kiến»
// thì mốc sẵn sàng cũ chỉ còn được tính vào kho.
export function levelCounts(data: ProgressData, target: string): LevelCounts {
  const counts = {
    draft_done: 0,
    edited: 0,
    published: 0,
    stock: 0,
    archived: 0,
  };
  for (const chapter of data.chapters) {
    const { live, ready, untargeted } = chapterStatus(data, chapter, target);
    const published = live !== null || untargeted?.stage === "published";
    const waiting = ready !== null || untargeted?.stage === "ready";
    const reopened = chapter.stage === "writing" || chapter.stage === "planned";
    const edited =
      published || chapter.stage === "edited" || (waiting && !reopened);
    if (edited || chapter.stage === "draft_done") counts.draft_done += 1;
    if (edited) counts.edited += 1;
    if (published) counts.published += 1;
    if (waiting && !published) counts.stock += 1;
  }
  // Chương ở Lưu trữ không còn nhãn để đọc, chỉ còn lần đăng.
  const archived = new Set(
    data.records.flatMap((item) =>
      item.archived_chapter ? [item.chapter_id] : [],
    ),
  );
  for (const chapterId of archived)
    if (liveRecord(data, chapterId, target)) counts.archived += 1;
  counts.published += counts.archived;
  return counts;
}

// Chương của một lần đăng, kể cả khi Chương đang ở Lưu trữ.
export function recordChapter(
  data: ProgressData,
  record: PublicationRecord,
): ProgressChapter | undefined {
  const chapter = data.chapters.find(
    (item) => item.chapter_id === record.chapter_id,
  );
  const archived = record.archived_chapter;
  if (chapter || !archived) return chapter;
  const { title, chapter_no, version_no } = archived;
  const { chapter_id, revision_id } = record;
  return {
    chapter_id,
    chapter_no,
    title,
    volume_id: null,
    stage: null,
    revisions:
      revision_id !== null && version_no !== null
        ? [{ revision_id, version_no, pickable: false }]
        : [],
  };
}

export const isUpdate = (data: ProgressData, ready: Readiness): boolean =>
  ready.is_update ??
  liveRecord(data, ready.chapter_id, ready.target_id) !== null;

// Các mốc sẵn sàng ở nơi mặc định nay dời được sang `to`. Chương đã đăng đúng bản đó ở `to` thì không còn gì để chờ.
export function movableReadiness(data: ProgressData, to: string): Readiness[] {
  const from = defaultTarget(data.targets)?.target_id;
  return data.readiness.filter((item) => {
    if (item.target_id !== from || from === to) return false;
    const live = latestRecord(data, item.chapter_id, to);
    return (
      data.chapters.some((chapter) => chapter.chapter_id === item.chapter_id) &&
      (live === null ||
        live.record_kind === "unpublish" ||
        live.revision_id !== item.revision_id)
    );
  });
}

export const defaultTarget = (
  targets: readonly PublishTarget[],
): PublishTarget | undefined =>
  targets.find((item) => item.is_default) ?? targets[0];

const startOfDay = (date: Date): number =>
  new Date(date.getFullYear(), date.getMonth(), date.getDate()).getTime();

const twoDigits = (value: number): string => String(value).padStart(2, "0");

// Ngày dạng 21/12/2026 theo múi giờ của máy.
export function formatDay(ms: number): string {
  const date = new Date(ms);
  return `${twoDigits(date.getDate())}/${twoDigits(date.getMonth() + 1)}/${date.getFullYear()}`;
}

export type DayResult =
  | { readonly kind: "ok"; readonly utc_ms: number }
  | { readonly kind: "invalid" | "future" };

// Hôm nay lấy giờ hiện tại, ngày đã qua lấy 12 giờ trưa để đổi múi giờ gần không lệch ngày.
export function parseDay(text: string, now: Date): DayResult {
  const match = /^(\d{1,2})\/(\d{1,2})\/(\d{4})$/.exec(text.trim());
  if (!match) return { kind: "invalid" };
  const [day, month, year] = match.slice(1).map(Number) as [
    number,
    number,
    number,
  ];
  const date = new Date(year, month - 1, day, 12);
  if (
    date.getFullYear() !== year ||
    date.getMonth() !== month - 1 ||
    date.getDate() !== day
  )
    return { kind: "invalid" };
  const today = startOfDay(now);
  if (startOfDay(date) > today) return { kind: "future" };
  return {
    kind: "ok",
    utc_ms: startOfDay(date) === today ? now.getTime() : date.getTime(),
  };
}
