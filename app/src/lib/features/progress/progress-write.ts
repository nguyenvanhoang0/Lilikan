// Chụp yêu cầu lúc bấm để gửi lại đúng việc, kể cả khi trang vừa đọc lại.
import type { AppCommands } from "../../bridge/app-commands";
import { newOpId } from "../../bridge/commands";
import type { OpId } from "../../types/gen/OpId";
import type { PubStoryProgressGetRes } from "../../types/gen/PubStoryProgressGetRes";
import type { ContextId } from "../../types/gen/ContextId";
import { t } from "../../i18n/translate";
import { chapterName } from "./labels";
import { PARAMS } from "../../types/gen/params";
import {
  changedSince,
  chaptersOfAction,
  type ProgressAction,
  type PublicationRecord,
} from "./progress";

const recordFields = (record: PublicationRecord) => ({
  target_id: record.target_id,
  published_link: record.published_link,
  published_utc_ms: record.published_utc_ms,
  tz_offset_min:
    record.tz_offset_min ??
    -new Date(record.published_utc_ms).getTimezoneOffset(),
});

export function prepare(
  app: AppCommands,
  context_id: ContextId,
  data: PubStoryProgressGetRes,
  action: ProgressAction,
) {
  const chapter = data.chapters.find(
    (c) => c.chapter_id === chaptersOfAction(action)[0],
  );
  const chapterNames = (ids: readonly string[]) =>
    ids
      .map((id) => data.chapters.find((c) => c.chapter_id === id))
      .flatMap((c) => (c ? [chapterName(c)] : []))
      .join(", ");
  const op_id =
    action.kind === "record"
      ? (action.record.publication_id as OpId)
      : action.kind === "record_many"
        ? (action.batch_id as OpId)
        : action.kind === "confirm"
          ? (action.readiness.progress_id as OpId)
          : newOpId();
  const send = () => {
    if (action.kind === "revoke")
      return app.pubReadinessRevoke({ op_id, progress_id: action.progress_id });
    if (action.kind === "revoke_untargeted")
      return app.libProgressRevoke({ op_id, progress_id: action.progress_id });
    if (action.kind === "void_many")
      return app.pubRecordVoid({
        op_id,
        context_id,
        pick: { kind: "batch", id: action.batch_id },
      });
    if (action.kind === "record_many")
      return app
        .pubRecordAddMany({
          op_id,
          context_id,
          language_tag: data.language_tag,
          target_id: action.records[0].target_id,
          items: action.records.map((record) => {
            const { published_utc_ms, tz_offset_min } = recordFields(record);
            const item = data.chapters.find(
              (c) => c.chapter_id === record.chapter_id,
            );
            if (!item || (record.revision_id && !item.doc_id))
              throw new Error("Missing chapter");
            return {
              chapter_id: item.chapter_id,
              date: { published_utc_ms, tz_offset_min },
              revisions: record.revision_id
                ? [{ doc_id: item.doc_id!, revision_id: record.revision_id }]
                : [],
            };
          }),
        })
        .then((res) => {
          // Cửa sổ khác vừa ghi: lõi không ghi gì, nêu tên các Chương vướng.
          if (res.kind === "blocked")
            throw Object.assign(new Error("Blocked batch"), {
              code: "conflict.state",
              text: t("progress.many.blocked", {
                names: chapterNames(res.chapters.map((c) => c.chapter_id)),
              }),
            });
          return res;
        });
    if (action.kind === "void")
      return app.pubRecordVoid({
        op_id,
        context_id,
        pick: { kind: "publication", id: action.publication_id },
      });
    // Chỉ sửa ngày, liên kết thì không cần Doc của Chương.
    if (action.kind === "update" && !action.revision_id)
      return app.pubRecordUpdate({
        op_id,
        publication_id: action.publication_id,
        published_link: action.published_link,
        ...(action.date && { date: action.date }),
        ...(action.revision_id === null && { revisions: [] }),
      });
    if (!chapter) throw new Error("Missing chapter");
    const base = {
      op_id,
      context_id,
      chapter_id: chapter.chapter_id,
      language_tag: data.language_tag,
    };
    if (action.kind === "record" && !action.record.revision_id)
      return app.pubRecordAdd({
        ...base,
        ...recordFields(action.record),
        // «Chưa rõ bản», gắn sau bằng `pub_record_bind`.
        revisions: [],
      });
    const doc_id = chapter.doc_id;
    if (!doc_id) throw new Error("Missing document");
    if (action.kind === "bind")
      return app.pubRecordBind({
        op_id,
        publication_id: action.publication_id,
        revisions: [{ doc_id, revision_id: action.revision_id }],
      });
    if (action.kind === "update")
      return app.pubRecordUpdate({
        op_id,
        publication_id: action.publication_id,
        published_link: action.published_link,
        ...(action.date && { date: action.date }),
        revisions: [{ doc_id, revision_id: action.revision_id! }],
      });
    if (action.kind === "confirm")
      return app.pubReadinessConfirm({
        ...base,
        doc_id,
        target_id: action.readiness.target_id,
        revision_id: action.readiness.revision_id,
      });
    if (action.kind !== "record") throw new Error("Unknown action");
    return app.pubRecordAdd({
      ...base,
      ...recordFields(action.record),
      revisions: [{ doc_id, revision_id: action.record.revision_id! }],
    });
  };
  const name =
    action.kind === "record_many" || action.kind === "void_many"
      ? t("progress.many.name", { count: action.records.length })
      : chapter
        ? chapterName(chapter)
        : "";
  return {
    send,
    // Chỉ dùng ảnh mới của chính Truyện sau khi gửi lại gặp xung đột.
    reached(current: PubStoryProgressGetRes) {
      if (
        !current.enabled ||
        current.language_tag !== data.language_tag ||
        !current.chapters.some((c) => c.chapter_id === chapter?.chapter_id)
      )
        return false;
      if (action.kind === "bind") {
        const original = data.records.find(
          (r) => r.publication_id === action.publication_id,
        );
        return (
          !!original &&
          current.records.some(
            (r) =>
              r.publication_id === original.publication_id &&
              r.chapter_id === action.chapter_id &&
              r.target_id === original.target_id &&
              r.language_tag === original.language_tag &&
              r.revision_id === action.revision_id,
          )
        );
      }
      if (action.kind === "record_many")
        return (
          changedSince(current.records as PublicationRecord[], action.records)
            .length === 0
        );
      if (action.kind === "void_many")
        return (
          changedSince(current.records as PublicationRecord[], action.records)
            .length === action.records.length
        );
      if (action.kind === "void")
        return !current.records.some(
          (r) => r.publication_id === action.publication_id,
        );
      if (action.kind === "update") {
        const now = current.records.find(
          (r) => r.publication_id === action.publication_id,
        );
        return (
          !!now &&
          now.published_link === action.published_link &&
          (!action.date ||
            now.published_utc_ms === action.date.published_utc_ms) &&
          (action.revision_id === undefined ||
            now.revision_id === action.revision_id)
        );
      }
      if (action.kind !== "revoke" && action.kind !== "revoke_untargeted")
        return false;
      const key = action.kind === "revoke" ? "readiness" : "untargeted";
      return (
        data[key].some(
          (m) =>
            m.chapter_id === action.chapter_id &&
            m.progress_id === action.progress_id,
        ) && !current[key].some((m) => m.progress_id === action.progress_id)
      );
    },
    name:
      action.kind === "record" && action.record.published_link
        ? t("progress.job", { name, link: action.record.published_link })
        : name,
  };
}

export async function attempt<T>(send: () => Promise<T>) {
  let timer: ReturnType<typeof setTimeout> | undefined;
  try {
    return await Promise.race([
      send(),
      new Promise<never>((_, reject) => {
        timer = setTimeout(
          () =>
            reject(
              Object.assign(new Error("Timeout"), {
                code: "op.timeout",
                retry: true,
              }),
            ),
          PARAMS.luu.cho_ket_qua_toi_da,
        );
      }),
    ]);
  } finally {
    clearTimeout(timer);
  }
}

// Gửi lần lượt từng bước; mất phản hồi thì gửi lại bước đó một lần. Bước đã xong không gửi lại ở lần gọi sau, nên mỗi
// bước phải giữ nguyên `op_id`. `left` là số bước chưa xong.
export function sendSteps(steps: readonly (() => Promise<unknown>)[]) {
  const left = [...steps];
  const send = async (): Promise<void> => {
    for (let step = left[0]; step; step = left[0]) {
      try {
        await attempt(step);
      } catch (e) {
        const { retry, code } = e as { retry?: boolean; code?: string };
        if (!retry || code === "db.disk_full") throw e;
        await attempt(step);
      }
      left.shift();
    }
  };
  return { send, left: () => left.length };
}
