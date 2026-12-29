// Chụp yêu cầu lúc bấm để gửi lại đúng việc, kể cả khi trang vừa đọc lại.
import type { AppCommands } from "../../bridge/app-commands";
import { newOpId } from "../../bridge/commands";
import type { OpId } from "../../types/gen/OpId";
import type { PubStoryProgressGetRes } from "../../types/gen/PubStoryProgressGetRes";
import type { ContextId } from "../../types/gen/ContextId";
import { t } from "../../i18n/translate";
import { chapterName } from "./labels";
import { PARAMS } from "../../types/gen/params";
import { chapterOfAction, type ProgressAction } from "./progress";

export function prepare(
  app: AppCommands,
  context_id: ContextId,
  data: PubStoryProgressGetRes,
  action: ProgressAction,
) {
  const chapter = data.chapters.find(
    (c) => c.chapter_id === chapterOfAction(action),
  );
  const op_id =
    action.kind === "record"
      ? (action.record.publication_id as OpId)
      : action.kind === "confirm"
        ? (action.readiness.progress_id as OpId)
        : newOpId();
  const send = () => {
    if (action.kind === "revoke")
      return app.pubReadinessRevoke({ op_id, progress_id: action.progress_id });
    if (action.kind === "revoke_untargeted")
      return app.libProgressRevoke({ op_id, progress_id: action.progress_id });
    if (!chapter?.doc_id) throw new Error("Missing document");
    const base = {
      op_id,
      context_id,
      chapter_id: chapter.chapter_id,
      language_tag: data.language_tag,
    };
    const doc_id = chapter.doc_id;
    if (action.kind === "bind")
      return app.pubRecordBind({
        op_id,
        publication_id: action.publication_id,
        revisions: [{ doc_id, revision_id: action.revision_id }],
      });
    if (action.kind === "confirm")
      return app.pubReadinessConfirm({
        ...base,
        doc_id,
        target_id: action.readiness.target_id,
        revision_id: action.readiness.revision_id,
      });
    if (action.kind !== "record" || !action.record.revision_id)
      throw new Error("Missing revision");
    const { target_id, published_link, published_utc_ms, revision_id } =
      action.record;
    return app.pubRecordAdd({
      ...base,
      target_id,
      published_link,
      published_utc_ms,
      tz_offset_min:
        action.record.tz_offset_min ??
        -new Date(published_utc_ms).getTimezoneOffset(),
      revisions: [{ doc_id, revision_id }],
    });
  };
  const name = chapter ? chapterName(chapter) : chapterOfAction(action);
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
