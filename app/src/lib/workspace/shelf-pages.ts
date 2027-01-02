// Đọc danh sách Truyện trên Kệ (phiếu P-C43): cỡ trang và vòng đọc hết các trang, dùng chung cho mọi màn.
import type { LibShelfListReq } from "../types/gen/LibShelfListReq";
import type { LibShelfListRes } from "../types/gen/LibShelfListRes";
import type { StoryId } from "../types/gen/StoryId";

// Giá trị mặc định của `lib.page_size` trong danh_muc_ma.toml; lõi dùng cùng giá trị khi `limit` trống.
export const DEFAULT_SHELF_PAGE_SIZE = 24;

type ShelfStory = LibShelfListRes["stories"][number];

export interface ShelfStories {
  readonly library_context_id: LibShelfListRes["library_context_id"];
  readonly library_id: LibShelfListRes["library_id"];
  readonly stories: ShelfStory[];
}

// `read` trả `null` khi nơi gọi đã nhận lỗi và muốn dùng phần đọc được.
export async function readShelfStories(
  read: (req: LibShelfListReq) => Promise<LibShelfListRes | null>,
  sort: LibShelfListReq["sort"] = null,
): Promise<ShelfStories> {
  // Kệ đổi thứ tự giữa hai trang thì một Truyện có thể về hai lần.
  const found = new Map<StoryId, ShelfStory>();
  let offset = 0;
  for (;;) {
    const page = await read({ offset, limit: null, sort, title_filter: null });
    for (const story of page?.stories ?? []) found.set(story.story_id, story);
    offset += page?.stories.length ?? 0;
    if (!page?.stories.length || offset >= page.total_stories)
      return {
        library_context_id: page?.library_context_id ?? null,
        library_id: page?.library_id ?? null,
        stories: [...found.values()],
      };
  }
}
