// Lưu trữ từ trang Truyện, trang Quyển trên kho thật (phiếu P-E33): đọc số đi cùng, ghi, hoàn tác và câu chữ. Mỗi lượt
// một `op_id`, gửi lại khi chưa rõ kết quả thì dùng đúng `op_id` đó (MHT-06).
import type { AppCommands } from "../../bridge/app-commands";
import type { ArchiveRequest } from "../../bridge/archive-request";
import { newOpId } from "../../bridge/commands";
import { answered } from "../../bridge/deadline";
import { t } from "../../i18n/translate";
import type { ChapterId } from "../../types/gen/ChapterId";
import type { OpId } from "../../types/gen/OpId";
import type { VaultArchivePreviewRes } from "../../types/gen/VaultArchivePreviewRes";
import type { VolumeId } from "../../types/gen/VolumeId";
import { countAll, type Group } from "./archive";
import type { GroupLine } from "./group-line";
import { groupLines, volumeName, volumeShort, withAttached } from "./labels";
import { errorCode, isRefused } from "./vault-restore";
import { chapterName } from "./vault-rows";

export interface Seen {
  readonly preview: VaultArchivePreviewRes;
  // Câu về Timeline, Wiki ở hộp chỉ hiện khi công cụ đang bật ở Truyện.
  readonly timeline: boolean;
  readonly wiki: boolean;
  // Lượt mệnh đề mất chỗ theo mục này (phiếu P-E42); `null` khi không có lượt nào.
  readonly turns: {
    readonly count: number;
    // Số lượt thành việc mới ở Cần xử lý nếu không ẩn.
    readonly reviews: number;
  } | null;
}

export interface Attempt {
  readonly request: ArchiveRequest;
  readonly op_id: OpId;
  // `null`: chưa đọc được số đi cùng nên chưa được ghi.
  seen: Seen | null;
  // «Ẩn luôn các lượt này»; `null` là chưa hỏi, lõi theo thiết lập của Truyện.
  hideTurns: boolean | null;
}

export const newAttempt = (request: ArchiveRequest): Attempt => ({
  request,
  op_id: newOpId(),
  seen: null,
  hideTurns: null,
});

const HIDE_TURNS = "prop.hide_orphans_on_delete";

// Đọc số đi cùng vào `attempt.seen`, và chọn sẵn ô ẩn lượt theo thiết lập của Truyện.
export async function readInto(
  app: AppCommands,
  attempt: Attempt,
): Promise<Seen> {
  const { request } = attempt;
  const [seen, turns] = await Promise.all([
    readSeen(app, request),
    countTurns(app, request),
  ]);
  if (turns && attempt.hideTurns === null) {
    const { settings } = await app.cfgScopeGet({
      target: { kind: "story", id: request.story.id },
    });
    attempt.hideTurns = settings[HIDE_TURNS]?.value === true;
  }
  attempt.seen = { ...seen, turns };
  return attempt.seen;
}

async function countTurns(
  app: AppCommands,
  { kind, id, story }: ArchiveRequest,
): Promise<Seen["turns"]> {
  if (kind === "doc") return null;
  const { context_id } = await app.libStoryGet({ story_id: story.id });
  const { turn_count, review_count } = await app.propChapterTurnsCount({
    context_id,
    ...(kind === "volume"
      ? { volume_id: id as VolumeId }
      : { chapter_id: id as ChapterId }),
  });
  return turn_count > 0 ? { count: turn_count, reviews: review_count } : null;
}

async function readSeen(
  app: AppCommands,
  { id, story }: ArchiveRequest,
): Promise<Omit<Seen, "turns">> {
  const [preview, tools] = await Promise.all([
    app.vaultArchivePreview({ object_id: id }),
    app.features
      .read({ kind: "story", id: story.id }, ["tl.lin", "wiki.prof"])
      // Chưa biết thì nói đủ.
      .catch(() => ({ "tl.lin": true, "wiki.prof": true })),
  ]);
  return { preview, timeline: tools["tl.lin"], wiki: tools["wiki.prof"] };
}

// Chương không có gì đi kèm và bản thảo thì lưu trữ ngay, có Hoàn tác.
export const needsReview = ({ preview, turns }: Seen): boolean =>
  turns !== null ||
  preview.item_kind === "volume" ||
  (preview.item_kind === "chapter" && preview.extra);

// Trả `false` khi Quyển trống bị xóa hẳn: theo điều lõi vừa làm, không theo số đọc trước.
export async function writeArchive(
  app: AppCommands,
  { request, op_id, hideTurns }: Attempt,
): Promise<boolean> {
  const choice = hideTurns === null ? {} : { hide_turns: hideTurns };
  if (request.kind !== "volume") {
    await answered(
      "vaultArchive",
      app.vaultArchive({
        op_id,
        object_id: request.id,
        undo_of_op_id: null,
        ...choice,
      }),
    );
    return true;
  }
  const { archived } = await answered(
    "libVolumeDelete",
    app.libVolumeDelete({
      op_id,
      story_id: request.story.id,
      volume_id: request.id as VolumeId,
      context_id: null,
      mode: "archive",
      ...choice,
    }),
  );
  return archived;
}

// Gọi lại cùng hàm trả về là gửi lại cùng lượt hoàn tác.
export function undoArchive(
  app: AppCommands,
  { request, op_id: undo_of_op_id }: Attempt,
  archived: boolean,
): () => Promise<unknown> {
  const op_id = newOpId();
  return () =>
    archived
      ? answered(
          "vaultRestore",
          app.vaultRestore({
            op_id,
            object_id: request.id,
            outside_volume: false,
          }),
        )
      : answered(
          "libVolumeDeleteUndo",
          app.libVolumeDeleteUndo({ op_id, undo_of_op_id }),
        );
}

// Lõi từ chối trước khi ghi, gửi lại cũng vậy. Lỗi khác thì chưa biết đã ghi hay chưa.
export const surelyRefused = (error: unknown): boolean =>
  isRefused(error) || errorCode(error) === "conflict.edit_rights";

export function groupsOf({ preview }: Seen): Group[] {
  const groups: Group[] =
    preview.item_kind === "volume"
      ? [
          { code: "chapter", count: preview.chapters },
          { code: "doc", count: preview.drafts },
        ]
      : preview.item_kind === "chapter"
        ? [
            { code: "chapter_doc", count: preview.attached.docs },
            { code: "chapter_note", count: preview.attached.notes },
            { code: "doc_version", count: preview.attached.versions },
          ]
        : [];
  return groups.filter(({ count }) => count > 0);
}

// Quyển đếm theo mục sẽ thành hàng ở trang Lưu trữ; ba số theo Chương nằm ở dòng phụ.
export function linesOf(seen: Seen): GroupLine[] {
  const { preview } = seen;
  const groups = groupsOf(seen);
  const lines = groupLines(groups);
  if (preview.item_kind !== "volume") return lines;
  return lines.map((line, index) =>
    groups[index]?.code === "chapter"
      ? {
          ...line,
          detail: t("archive.preview.chapter_detail", {
            docs: preview.attached.docs,
            notes: preview.attached.notes,
            versions: preview.attached.versions,
          }),
        }
      : { ...line, title: t("archive.group.volume_drafts") },
  );
}

// Bản thảo chưa đặt tên thì trang gửi dòng chữ đầu, để tác giả nhận ra nó.
const titleOf = ({ request, seen }: Attempt): string =>
  seen?.preview.title.trim() || request.title.trim();

// Tên trong câu: «Chương 12 · Cầu Bến Gió», «Quyển 2 · Gió chướng», còn tên trơ thì trong ngoặc kép.
export function nameOf(attempt: Attempt): string {
  const { request, seen } = attempt;
  const { kind } = request;
  const title = titleOf(attempt);
  if (kind === "volume")
    return volumeName({ number: request.number ?? 0, title });
  const number =
    seen?.preview.item_kind === "chapter"
      ? seen.preview.number
      : request.number;
  if (kind === "chapter" && number !== null) return chapterName(number, title);
  return t("archive.quoted", {
    name:
      kind === "chapter"
        ? chapterName(null, title)
        : title || t("archive.untitled"),
  });
}

// Bản thảo và Chương không có gì đáng kể đi cùng thì câu báo không ghi số.
export const attachedCount = (seen: Seen | null): number =>
  seen && needsReview(seen) ? countAll(groupsOf(seen)) : 0;

export function doneText(attempt: Attempt, archived: boolean): string {
  const name = nameOf(attempt);
  if (!archived) return t("archive.toast.deleted", { name });
  const text = t("archive.toast.archived", {
    name: withAttached(name, attachedCount(attempt.seen)),
  });
  const reviews = attempt.hideTurns ? 0 : (attempt.seen?.turns?.reviews ?? 0);
  return reviews > 0
    ? t("archive.turns.review", { text, count: reviews })
    : text;
}

export function undoneText(attempt: Attempt): string {
  const { request } = attempt;
  const { kind, volume, number } = request;
  const story = storyName(request);
  if (kind === "volume")
    return t("archive.toast.volume_undone", {
      volume: volumeShort(number ?? 0),
      story,
    });
  // Không ghi số Chương: Chương khác có thể đã đổi chỗ nên số lúc trở lại có thể khác.
  return t("archive.toast.archive_undone", {
    name:
      titleOf(attempt) ||
      t(kind === "chapter" ? "library.chapter.untitled" : "archive.untitled"),
    place: volume
      ? volumeName(volume)
      : t(
          kind === "chapter"
            ? "archive.place.chapters_outside"
            : "archive.place.story_drafts",
          { story },
        ),
  });
}

export const storyName = ({ story }: ArchiveRequest): string =>
  story.title.trim() || t("library.story.untitled");
