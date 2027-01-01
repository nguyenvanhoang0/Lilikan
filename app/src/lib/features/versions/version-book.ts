// Phiên bản của một Doc và ba việc ghi lên đó, theo đúng quy tắc của lõi ở `n4_versions` (phiếu P-B82). Mọi hàm là
// hàm thuần, trả sổ mới; phiếu nối lệnh thay chúng bằng `ver_create`, `ver_set_main` và đọc lại `ver_list`.
import type { CheckpointInfo } from "../../types/gen/CheckpointInfo";
import type { DocVersionInfo } from "../../types/gen/DocVersionInfo";
import type { RevisionInfo } from "../../types/gen/RevisionInfo";
import type { VerListRes } from "../../types/gen/VerListRes";
import type { JsonValue } from "../../types/gen/serde_json/JsonValue";

export interface VersionBook {
  // `revisions` xếp theo thứ tự ghi, lần ghi sau đứng sau.
  readonly list: VerListRes;
  readonly contents: Readonly<Record<string, JsonValue>>;
}

// Việc của nhóm «24 giờ qua» do nơi giữ sổ làm.
export interface DayMarkActions {
  // Số tiếng của các mốc đã đọc, theo mã mốc.
  readonly words: ReadonlyMap<string, number>;
  readonly count: (revisionId: string) => Promise<void>;
  readonly open: (mark: RevisionInfo, name: string, command: string) => void;
}

export function versionOf(
  list: VerListRes,
  versionId: string,
): DocVersionInfo | undefined {
  return list.versions.find((item) => item.version_id === versionId);
}

export function workingVersionId(list: VerListRes): string | undefined {
  return list.revisions.find(
    (item) => item.revision_id === list.working_revision_id,
  )?.version_id;
}

// Bản mới trên đầu, so theo số: v10 đứng trên v9.
export function newestFirst(list: VerListRes): DocVersionInfo[] {
  return list.versions.toSorted((a, b) => b.version_no - a.version_no);
}

// Mốc cuối phiên của một phiên bản, mới trước. Phiên không đổi chữ trỏ về cùng một mốc: chỉ kê một lần.
export function sessionMarks(
  list: VerListRes,
  versionId: string,
): CheckpointInfo[] {
  const seen = new Set<string>();
  return list.checkpoints
    .filter(
      (item) =>
        item.version_id === versionId && item.checkpoint_kind === "session_end",
    )
    .toSorted((a, b) => b.created_utc_ms - a.created_utc_ms)
    .filter(({ revision_id }) => {
      if (seen.has(revision_id)) return false;
      seen.add(revision_id);
      return true;
    });
}

// Mốc trong 24 giờ qua của một phiên bản, mới trước. Bản cuối của phiên bản là chữ đang có nên không kê.
export function dayMarks(
  list: VerListRes,
  versionId: string,
): { readonly points: RevisionInfo[]; readonly saves: RevisionInfo[] } {
  const tip = versionOf(list, versionId)?.tip_revision_id;
  const own = (items: readonly RevisionInfo[]) =>
    items
      .filter(
        (item) => item.version_id === versionId && item.revision_id !== tip,
      )
      .toReversed();
  return {
    points: own(list.last_day.day_points),
    saves: own(list.last_day.latest_saves),
  };
}

export const hasDayMarks = (list: VerListRes, versionId: string): boolean => {
  const { points, saves } = dayMarks(list, versionId);
  return points.length + saves.length > 0;
};

// Lần lưu cuối có đổi chữ của một phiên bản; bản vừa chép, chưa sửa thì không có.
export function lastEdited(
  list: VerListRes,
  versionId: string,
): number | undefined {
  return list.revisions
    .filter((item) => item.version_id === versionId && item.is_content_write)
    .map((item) => item.saved_utc_ms)
    .toSorted((a, b) => b - a)[0];
}

// Đã tự chọn bản này làm bản chính thì không còn gì để đặt; bản chính tự động vẫn ghim được.
export function canSetMain(list: VerListRes, versionId: string): boolean {
  return list.main_auto || list.main_version_id !== versionId;
}

// Số của phiên bản sắp tạo, theo lõi: số của phiên bản đã bỏ không cấp lại. Lõi không báo thì là số kế tiếp trên màn.
export const nextVersionNo = (list: VerListRes): number =>
  list.next_version_no ??
  Math.max(0, ...list.versions.map((item) => item.version_no)) + 1;

export function tipContent(book: VersionBook, versionId: string): JsonValue {
  const tip = versionOf(book.list, versionId)?.tip_revision_id;
  return (tip === undefined ? undefined : book.contents[tip]) ?? null;
}

interface NewVersion {
  readonly version_id: string;
  readonly revision_id: string;
  readonly label: string | null;
  // Mốc được chép; không có thì là bản đang viết.
  readonly source?: string | null;
  readonly now: number;
}

// Bản sao của mốc nguồn, và chỗ viết chuyển sang đó. Chép không tính là ghi nội dung, nên bản chính tự động
// chưa đổi cho tới khi có chữ mới.
export function createVersion(
  book: VersionBook,
  { version_id, revision_id, label, source: chosen, now }: NewVersion,
): VersionBook {
  const { list, contents } = book;
  const source = chosen ?? list.working_revision_id;
  const version: DocVersionInfo = {
    version_id,
    version_no: nextVersionNo(list),
    label,
    source_revision_id: source,
    tip_revision_id: revision_id,
    created_utc_ms: now,
  };
  const revision: RevisionInfo = {
    revision_id,
    version_id,
    parent_revision_id: source,
    save_kind: "manual",
    is_content_write: false,
    saved_utc_ms: now,
  };
  return {
    list: {
      ...list,
      working_revision_id: revision_id,
      next_version_no: version.version_no + 1,
      versions: [...list.versions, version],
      revisions: [...list.revisions, revision],
    },
    contents: { ...contents, [revision_id]: contents[source] ?? null },
  };
}

// Lưu chữ mới vào bản đang viết. Bản chính tự động theo bản vừa ghi.
export function recordWrite(
  book: VersionBook,
  write: { revision_id: string; content: JsonValue; now: number },
): VersionBook {
  const { list, contents } = book;
  const versionId = workingVersionId(list);
  if (versionId === undefined) return book;
  const revision: RevisionInfo = {
    revision_id: write.revision_id,
    version_id: versionId,
    parent_revision_id: list.working_revision_id,
    save_kind: "auto",
    is_content_write: true,
    saved_utc_ms: write.now,
  };
  return {
    list: {
      ...list,
      main_version_id: list.main_auto ? versionId : list.main_version_id,
      working_revision_id: write.revision_id,
      versions: list.versions.map((item) =>
        item.version_id === versionId
          ? { ...item, tip_revision_id: write.revision_id }
          : item,
      ),
      revisions: [...list.revisions, revision],
    },
    contents: { ...contents, [write.revision_id]: write.content },
  };
}

// `null` bật lại tự động: bản chính là bản có lần ghi nội dung cuối. Chỗ đang viết giữ nguyên (P-F46).
export function setMain(
  book: VersionBook,
  versionId: string | null,
): VersionBook {
  const { list } = book;
  const main =
    versionId ??
    (list.main_auto
      ? list.main_version_id
      : (list.revisions.findLast((item) => item.is_content_write)?.version_id ??
        list.main_version_id));
  if (!versionOf(list, main)) return book;
  return {
    ...book,
    list: { ...list, main_version_id: main, main_auto: versionId === null },
  };
}

// Dời chỗ viết sang một phiên bản, bản chính giữ nguyên.
export function setWorking(book: VersionBook, versionId: string): VersionBook {
  const tip = versionOf(book.list, versionId)?.tip_revision_id;
  if (tip === undefined) return book;
  return { ...book, list: { ...book.list, working_revision_id: tip } };
}

// Phiên bản vừa tạo, chưa có chữ mới và chưa là bản chính: còn bỏ đi được.
export function isUntouched(list: VerListRes, versionId: string): boolean {
  return (
    list.main_version_id !== versionId &&
    !list.revisions.some(
      (item) => item.version_id === versionId && item.is_content_write,
    )
  );
}

export function removeVersion(
  book: VersionBook,
  versionId: string,
  returnRevisionId: string,
): VersionBook {
  const { list } = book;
  return {
    ...book,
    list: {
      ...list,
      working_revision_id:
        workingVersionId(list) === versionId
          ? returnRevisionId
          : list.working_revision_id,
      versions: list.versions.filter((item) => item.version_id !== versionId),
      revisions: list.revisions.filter((item) => item.version_id !== versionId),
      checkpoints: list.checkpoints.filter(
        (item) => item.version_id !== versionId,
      ),
    },
  };
}

export function renameVersion(
  book: VersionBook,
  versionId: string,
  label: string | null,
): VersionBook {
  return {
    ...book,
    list: {
      ...book.list,
      versions: book.list.versions.map((item) =>
        item.version_id === versionId ? { ...item, label } : item,
      ),
    },
  };
}
