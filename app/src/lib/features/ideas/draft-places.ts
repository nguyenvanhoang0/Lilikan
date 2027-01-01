// Nơi bản thảo mới của «Viết từ ý này» có thể nằm (phiếu P-F38): một nơi thì viết luôn, nhiều nơi thì hỏi.
import type { IdeaUsingStory } from "../../types/gen/IdeaUsingStory";

// `filter` là phạm vi đang lọc ở danh sách, trống là mọi nơi. Ý của một Truyện không dùng chung, nên chỉ có một nơi.
export function draftPlaces(
  ideaScope: string,
  usedIn: readonly IdeaUsingStory[],
  filter: string,
): string[] {
  if (usedIn.some((story) => story.id === filter)) return [filter];
  return [ideaScope, ...usedIn.map((story) => story.id)];
}
