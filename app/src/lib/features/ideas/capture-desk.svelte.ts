// Chữ của hộp «Ghi ý», dùng chung giữa trang Ý tưởng và vỏ app (phiếu P-F11): lỡ đóng hộp hay đổi màn thì còn, mỗi kho
// một đoạn. Ô ghi ý ở con trỏ (P-E29) giữ đoạn riêng, vì Esc ở đó nghĩa là bỏ.
import type { AppCommands } from "../../bridge/app-commands";
import type { LibraryId } from "../../types/gen/LibraryId";
import type { Story } from "../../types/gen/Story";
import { storyName } from "./labels";
import { IdeaCapture } from "../../workspace/idea-capture.svelte";

export class CaptureDesk {
  // Tăng sau mỗi lượt ghi để trang Ý tưởng đang mở đọc lại.
  version = $state(0);
  // Phạm vi trang Ý tưởng đang lọc; rỗng là không lọc.
  scope = "";
  readonly capture: IdeaCapture;

  constructor(api: AppCommands) {
    this.capture = new IdeaCapture(api, () => (this.version += 1));
  }
}

const desks = new WeakMap<AppCommands, CaptureDesk>();

export function captureDesk(api: AppCommands): CaptureDesk {
  let desk = desks.get(api);
  if (!desk) {
    desk = new CaptureDesk(api);
    desks.set(api, desk);
  }
  return desk;
}

// Mọi nơi chứa được ý: Thư viện và mọi Truyện, đọc hết các trang. Truyện chưa đặt tên mang tên thay.
export async function readScopes(
  api: AppCommands,
): Promise<{ library: LibraryId | null; stories: Story[] }> {
  const stories: Story[] = [];
  for (;;) {
    const res = await api.libShelfList({
      offset: stories.length,
      limit: null,
      sort: "title_asc",
      title_filter: null,
    });
    stories.push(
      ...res.stories.map((story) => ({
        ...story,
        title: storyName(story.title),
      })),
    );
    if (!res.stories.length || stories.length >= res.total_stories)
      return { library: res.library_id, stories };
  }
}
