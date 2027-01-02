// Tên và chỗ của Doc đã biết trong phiên (phiếu P-E79): trang Truyện ghi sẵn, để Soạn thảo có tên Chương đúng ngay từ
// khung hình đầu. Soạn thảo vẫn đọc lại chỗ của Doc khi mở.
import type { AppCommands } from "../../bridge/app-commands";
import { vaultMemory } from "../../shell/session-memory";
import type { DocTarget } from "../../types/gen/DocTarget";
import type { LibDocPlaceGetRes } from "../../types/gen/LibDocPlaceGetRes";
import type { StoryRead } from "./library-adapter";

export const placeKey = ({ context_id, doc_id }: DocTarget): string =>
  JSON.stringify([context_id, doc_id]);

export const placeMemory = (
  commands: AppCommands,
): Map<string, LibDocPlaceGetRes> =>
  vaultMemory(
    commands,
    "library.places",
    () => new Map<string, LibDocPlaceGetRes>(),
  );

export function keepChapterPlaces(
  places: Map<string, LibDocPlaceGetRes>,
  { story: { story, context_id, volumes }, chapters }: StoryRead,
): void {
  const titles = new Map(volumes.map((item) => [item.volume_id, item.title]));
  for (const { doc_id, chapter_id, chapter_no, volume_id, title } of chapters)
    if (doc_id !== null)
      places.set(placeKey({ context_id, doc_id }), {
        kind: "chapter",
        story_id: story.story_id,
        story_title: story.title,
        volume_id,
        volume_title:
          volume_id === null ? null : (titles.get(volume_id) ?? null),
        chapter_id,
        title,
        chapter_no,
      });
}
