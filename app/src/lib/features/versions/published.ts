// Lần đăng của từng phiên bản trong cột Phiên bản (phiếu P-F46, ca 3, 3b, 3c), tính từ ảnh chụp Tiến độ của Truyện.
import type { DocId } from "../../types/gen/DocId";
import type { PubStoryProgressGetRes } from "../../types/gen/PubStoryProgressGetRes";
import type { StoryRecord } from "../../types/gen/StoryRecord";
import type { VerListRes } from "../../types/gen/VerListRes";

export interface PublishedVersion {
  readonly revisionId: string;
  // `null`: nhãn «Đã đăng» đặt lúc Đăng kỳ tắt, không có ngày và nơi đăng.
  readonly publishedUtcMs: number | null;
  // Số lần đăng ở mọi nơi đăng.
  readonly count: number;
  // Mọi lần đăng của bản này đều đã gỡ.
  readonly removed: boolean;
}

export function publishedVersions(
  progress: PubStoryProgressGetRes,
  docId: DocId,
  list: VerListRes,
): ReadonlyMap<string, PublishedVersion> {
  const chapter = progress.chapters.find((item) => item.doc_id === docId);
  const found = new Map<string, PublishedVersion>();
  if (!chapter) return found;

  // Mốc đã dọn khỏi lịch sử vẫn còn số phiên bản ở Tiến độ.
  const versionOfRevision = (revisionId: string): string | undefined => {
    const kept = list.revisions.find((item) => item.revision_id === revisionId);
    if (kept) return kept.version_id;
    const number = chapter.revisions.find(
      (item) => item.revision_id === revisionId,
    )?.version_no;
    return list.versions.find((item) => item.version_no === number)?.version_id;
  };
  const records = progress.records.filter(
    (item) =>
      item.chapter_id === chapter.chapter_id &&
      item.language_tag === progress.language_tag,
  );
  const replacer = new Map(
    records.flatMap((item) =>
      item.replaces_publication_id === null
        ? []
        : [[item.replaces_publication_id, item] as const],
    ),
  );
  // Đăng lại thay lần trước; lần cuối của chuỗi là gỡ thì bản đã gỡ.
  const takenDown = (record: StoryRecord): boolean => {
    let last = record;
    for (let next = replacer.get(last.publication_id); next;) {
      last = next;
      next = replacer.get(last.publication_id);
    }
    return last.record_kind === "unpublish";
  };

  for (const record of records) {
    if (record.record_kind === "unpublish" || record.revision_id === null)
      continue;
    const id = versionOfRevision(record.revision_id);
    if (id === undefined) continue;
    const before = found.get(id);
    const newer =
      !before || record.published_utc_ms >= (before.publishedUtcMs ?? 0);
    found.set(id, {
      revisionId: newer ? record.revision_id : before.revisionId,
      publishedUtcMs: newer ? record.published_utc_ms : before.publishedUtcMs,
      count: (before?.count ?? 0) + 1,
      removed: (before?.removed ?? true) && takenDown(record),
    });
  }
  for (const mark of progress.untargeted) {
    if (
      mark.chapter_id !== chapter.chapter_id ||
      mark.stage !== "published" ||
      mark.language_tag !== progress.language_tag
    )
      continue;
    const id = versionOfRevision(mark.revision_id);
    if (id !== undefined && !found.has(id))
      found.set(id, {
        revisionId: mark.revision_id,
        publishedUtcMs: null,
        count: 1,
        removed: false,
      });
  }
  return found;
}
