// Gói mẫu cho lệnh nhập gói (phiếu P-E28): một Truyện của kho mẫu, có mục mới và một Chương khác nội dung.
import type { Story } from "../types/gen/Story";
import type { VaultImportPreviewReq } from "../types/gen/VaultImportPreviewReq";
import type { VaultImportPreviewRes } from "../types/gen/VaultImportPreviewRes";

// Số bản ghi của gói mẫu, đủ cho vài lượt hỏi tiến độ.
export const SAMPLE_IMPORT_SIZE = 30;

const PACKAGE_UTC_MS = new Date(2025, 11, 5, 18, 2).getTime();
const DAY_MS = 24 * 60 * 60 * 1000;

export function sampleImportPreview(
  req: VaultImportPreviewReq,
  story: Story | undefined,
  chapters: readonly {
    readonly chapter_id: string;
    readonly story_id: string;
    readonly title: string;
    readonly chapter_no: number | null;
  }[],
): VaultImportPreviewRes {
  const own = chapters.filter(({ story_id }) => story_id === story?.story_id);
  const differing = own.slice(0, 1);
  return {
    status: "ready",
    package_path:
      req.package_path ??
      (req.source === "folder"
        ? "D:\\Gói\\Mua-gio-chuong"
        : "D:\\Gói\\Mua-gio-chuong.lilikan"),
    story_title: story?.title ?? null,
    package_utc_ms: PACKAGE_UTC_MS,
    new_count: 2,
    same_count: own.length - differing.length,
    kind_counts: [
      {
        kind: "chapter",
        new: 2,
        same: own.length - differing.length,
        different: differing.length,
        collides: 0,
      },
    ],
    items: differing.map(({ chapter_id: id, title, chapter_no }) => ({
      id,
      kind: "chapter",
      title: title || null,
      chapter_no,
      using_stories: [],
      identity_conflict: false,
      local_utc_ms: PACKAGE_UTC_MS + DAY_MS,
      incoming_utc_ms: PACKAGE_UTC_MS,
      copy_blocked: null,
      take_incoming_allowed: true,
      take_incoming_blocked: null,
      kept_local: [],
      settled_by_keeping: [],
      pulled_by: [],
    })),
    pulled_items: [],
    conflicts: [],
    story_copy_blocked: null,
    other_library: false,
    newer_unreadable: false,
    job_id: req.op_id,
    scope: { kind: "story", id: story?.story_id ?? "" },
    snapshot_commit_seq: 355,
    missing_endpoints: [],
    matches: [],
    unsupported_codecs: [],
  };
}
