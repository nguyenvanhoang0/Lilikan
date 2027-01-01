// Kiểu ngoặc kép của các Truyện đang có khung trong Soạn thảo (phiếu P-G69). Tách khỏi `StudioPage.svelte` vì tệp đó đã
// quá lớn.
import { SvelteMap } from "svelte/reactivity";
import type { WritingCommands } from "../lib/bridge/commands";
import {
  readStorySettings,
  storySettingsVersion,
} from "../lib/bridge/story-settings";
import type { QuoteStyle } from "../lib/editor/auto-pair";
import type { StoryId } from "../lib/types/gen/StoryId";

// Gọi lúc dựng thành phần. `stories` là ID cách nhau bằng dấu cách, để chỉ đọc lại khi tập Truyện đổi thật; `version`
// tăng thì cũng đọc lại. Chưa đọc xong hoặc đọc lỗi thì trả `undefined`: khung theo máy.
export function storyQuotes(
  commands: Pick<WritingCommands, "cfgScopeGet">,
  stories: () => string,
  version: () => unknown,
): (id: StoryId | null | undefined) => QuoteStyle | undefined {
  const styles = new SvelteMap<StoryId, QuoteStyle>();
  $effect(() => {
    void version();
    void storySettingsVersion();
    let stopped = false;
    for (const id of stories().split(" ").filter(Boolean) as StoryId[])
      void readStorySettings(commands, id).then(
        ({ quoteStyle }) => {
          if (!stopped) styles.set(id, quoteStyle.value);
        },
        () => undefined,
      );
    return () => {
      stopped = true;
    };
  });
  return (id) => (id ? styles.get(id) : undefined);
}
