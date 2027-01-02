// Ý để dành cho từng cảnh (phiếu P-K39). Cột Timeline và màn Timeline không biết Ý tưởng: vỏ đặt số đếm và chỗ mở ở
// đây, hai màn chỉ hiện dòng «2 ý để dành».
import { getContext, setContext } from "svelte";
import { SvelteMap } from "svelte/reactivity";
import type { WritingCommands } from "../bridge/commands";
import type { ContextId } from "../types/gen/ContextId";
import type { StoryId } from "../types/gen/StoryId";

export interface IdeaScene {
  // null ở Timeline độc lập.
  readonly story_id: StoryId | null;
  readonly scene_id: string;
  readonly title: string;
}

export interface SceneIdeas {
  // 0 khi cảnh không có ý, khi Ý tưởng tắt và khi chưa đọc được.
  countOf: (contextId: ContextId, sceneId: string) => number;
  // Màn đang hiện cảnh của ngữ cảnh này: đọc ngay và đọc lại khi kho đổi; trả hàm thôi theo dõi.
  watch: (contextId: ContextId) => () => void;
  // `place` là tham số của màn đang rời, để Lùi về đúng cảnh.
  open: (scene: IdeaScene, place?: URLSearchParams) => void;
}

// Số đếm của các ngữ cảnh đang hiện. Mỗi ngữ cảnh một câu hỏi cho mọi cảnh.
export class SceneIdeaCounts {
  readonly #commands: Pick<WritingCommands, "ideaSceneCounts">;
  readonly #counts = new SvelteMap<ContextId, ReadonlyMap<string, number>>();
  // eslint-disable-next-line svelte/prefer-svelte-reactivity -- Sổ nơi đang theo dõi, không vẽ theo.
  readonly #watched = new Map<ContextId, number>();
  // Một lượt đọc mỗi ngữ cảnh; kho đổi giữa chừng thì đọc thêm đúng một lần sau đó.
  // eslint-disable-next-line svelte/prefer-svelte-reactivity -- Sổ lượt đọc, không vẽ theo.
  readonly #running = new Map<ContextId, { again: boolean }>();

  constructor(commands: Pick<WritingCommands, "ideaSceneCounts">) {
    this.#commands = commands;
  }

  countOf(contextId: ContextId, sceneId: string): number {
    return this.#counts.get(contextId)?.get(sceneId) ?? 0;
  }

  watch(contextId: ContextId): () => void {
    this.#watched.set(contextId, (this.#watched.get(contextId) ?? 0) + 1);
    void this.#read(contextId);
    return () => {
      const left = (this.#watched.get(contextId) ?? 1) - 1;
      if (left > 0) this.#watched.set(contextId, left);
      else this.#watched.delete(contextId);
    };
  }

  // Một màn vừa ghi kho.
  refresh(): void {
    for (const contextId of this.#watched.keys()) void this.#read(contextId);
  }

  async #read(context_id: ContextId): Promise<void> {
    const running = this.#running.get(context_id);
    if (running) {
      running.again = true;
      return;
    }
    const run = { again: false };
    this.#running.set(context_id, run);
    do {
      run.again = false;
      try {
        const { scenes } = await this.#commands.ideaSceneCounts({ context_id });
        this.#counts.set(
          context_id,
          // eslint-disable-next-line svelte/prefer-svelte-reactivity -- Thay cả bảng sau mỗi lượt đọc.
          new Map(scenes.map(({ scene_id, count }) => [scene_id, count])),
        );
      } catch {
        // Dòng này chỉ là lối tắt tới Ý tưởng: đọc lỗi thì giữ số cũ, không che cảnh bằng câu lỗi.
      }
    } while (run.again);
    this.#running.delete(context_id);
  }
}

const SCENE_IDEAS = Symbol("scene-ideas");

export const provideSceneIdeas = (ideas: SceneIdeas) =>
  setContext(SCENE_IDEAS, ideas);

// Màn mẫu không có chỗ nối này.
export const sceneIdeas = (): SceneIdeas | undefined =>
  getContext<SceneIdeas | undefined>(SCENE_IDEAS);

// Địa chỉ của trang Ý tưởng khi lọc theo cảnh. Tên đi kèm để trang nói được cảnh nào mà không phải đọc Timeline.
export const sceneIdeaParams = ({
  story_id,
  scene_id,
  title,
}: IdeaScene): URLSearchParams =>
  // eslint-disable-next-line svelte/prefer-svelte-reactivity -- Chỉ dựng địa chỉ, không vẽ theo.
  new URLSearchParams({
    scene: scene_id,
    name: title,
    ...(story_id === null ? {} : { story: story_id }),
  });

export function readSceneIdeaParams(params: URLSearchParams): IdeaScene | null {
  const scene_id = params.get("scene");
  if (!scene_id) return null;
  return {
    scene_id,
    title: params.get("name") ?? "",
    story_id: params.get("story") as StoryId | null,
  };
}
