// Các Chương mang dấu «Đã đăng», cho trang Truyện và trang Quyển (phiếu P-F57): cùng lượt đọc, cùng luật với Tiến độ.
import type { ChapterId } from "../../types/gen/ChapterId";
import type { ContextId } from "../../types/gen/ContextId";
import type { PubStoryProgressGetReq } from "../../types/gen/PubStoryProgressGetReq";
import type { PubStoryProgressGetRes } from "../../types/gen/PubStoryProgressGetRes";
import { ALL, chapterStatus, type ProgressData } from "./progress";

interface Commands {
  pubStoryProgressGet(
    req: PubStoryProgressGetReq,
  ): Promise<PubStoryProgressGetRes>;
}

export async function readPublished(
  commands: Commands,
  contextId: ContextId,
): Promise<ReadonlySet<ChapterId>> {
  const res = await commands.pubStoryProgressGet({ context_id: contextId });
  const data = { ...res, connected: true, enabled_stages: [] } as ProgressData;
  return new Set(
    res.chapters.flatMap(({ chapter_id }, index) =>
      chapterStatus(data, data.chapters[index], ALL).stage === "published"
        ? [chapter_id]
        : [],
    ),
  );
}
