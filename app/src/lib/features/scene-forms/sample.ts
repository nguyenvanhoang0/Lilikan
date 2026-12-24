// Cảnh và Timeline mẫu (phiếu P-B71), dựng từ `SAMPLE_WORKSPACE`. Bộ mẫu chỉ có hai Chương và cảnh chưa gắn đoạn;
// Chương 11–13, bảng nối cảnh với đoạn và Timeline độc lập ghi ngay ở đây. Thay đổi giữ trong bộ nhớ, tải lại trang
// thì về như đầu.
import { createSubscriber } from "svelte/reactivity";
import type { DocContent } from "../../editor/create-editor";
import { SAMPLE_WORKSPACE } from "../../samples/workspace";
import type { ViewState } from "../../shell/view-state";
import {
  typeBefore,
  type ChapterItem,
  type Passage,
  type SceneItem,
  type StoryChoice,
  type TimelineItem,
  type WritingPlace,
} from "./scenes";

const story = SAMPLE_WORKSPACE.stories[0];
const DRAFT_TITLE = "Ghi chép về Bến Gió";

export const STORY_TITLE: string = story.title;
export const VOLUME_TITLE: string = SAMPLE_WORKSPACE.volumes[0].title;
export const SAMPLE_STORIES: readonly StoryChoice[] = SAMPLE_WORKSPACE.stories;

export const SAMPLE_CHAPTERS: readonly ChapterItem[] = [
  { chapter_id: "sample-ch11", chapter_no: 11, title: "Lá thư gấp tư" },
  { chapter_id: "sample-ch12", chapter_no: 12, title: "Cầu Bến Gió" },
  { chapter_id: "sample-ch13", chapter_no: 13, title: "Con nước ròng" },
];
export const OPEN_CHAPTER = SAMPLE_CHAPTERS[1];

const LINES: Record<string, readonly string[]> = {
  "sample-ch11": [
    "Lá thư gấp tư nằm dưới đáy rương, giấy đã ngả màu trà.",
    "Trong quán, người ta vẫn kể chuyện cha cô bằng giọng của mười năm trước.",
    "Hạnh nghe, không hỏi thêm câu nào.",
  ],
  "sample-ch12": [
    "Chiều xuống, nước bắt đầu ròng. Con đò của ông Sáu nằm nghiêng bên chân cầu.",
    "Hạnh bước lên cầu, từng nhịp ván kêu dưới chân. Gió chướng thổi ngược, cô phải nghiêng người mà đi.",
    "Ông Sáu không nói gì, chỉ chống sào cho con đò lùi khỏi bến.",
    "– Ông Sáu ơi, trời sắp mưa.",
    "Nước dâng dưới chân cầu, chậm và đục, mang theo mấy nhánh bần gãy.",
  ],
  "sample-ch13": [
    "Con nước ròng để lộ bãi bùn và những cọc bến cũ.",
    "Bên kia sông, ngọn đèn cuối cùng vừa tắt.",
  ],
};

function docOf(key: string, lines: readonly string[]): DocContent {
  return {
    type: "doc",
    content: lines.map((text, index) => ({
      type: "paragraph",
      attrs: { id: `${key}-p${index + 1}` },
      content: [{ type: "text", text }],
    })),
  };
}

const PLACED: Record<string, { chapter_id: string; passage: Passage | null }> =
  {
    "Chuyện cũ trong quán": {
      chapter_id: "sample-ch11",
      passage: { first: 2, last: 3 },
    },
    "Gặp ông lái đò": {
      chapter_id: "sample-ch12",
      passage: { first: 1, last: 1 },
    },
    "Nước dâng dưới cầu": {
      chapter_id: "sample-ch12",
      passage: { first: 5, last: 5 },
    },
    "Lời hẹn ở bến": { chapter_id: "sample-ch12", passage: null },
    "Đèn tắt bên sông": {
      chapter_id: "sample-ch13",
      passage: { first: 2, last: 2 },
    },
  };

const SCENES: readonly SceneItem[] = SAMPLE_WORKSPACE.tl_scenes.flatMap(
  ({ scene_id, title, type_code }) => {
    const place = PLACED[title];
    return place ? [{ scene_id, title, type_code, ...place }] : [];
  },
);

const FIRST_TYPE = "action";

const TIMELINES: readonly TimelineItem[] = [
  ...SAMPLE_WORKSPACE.tl_timelines.map(({ timeline_id, name }) => ({
    timeline_id,
    name,
    story_id: story.story_id,
    count: SAMPLE_WORKSPACE.tl_scenes.length,
  })),
  {
    timeline_id: "sample-tl-ben-gio",
    name: SAMPLE_STORIES[2].title,
    story_id: SAMPLE_STORIES[2].story_id,
    count: 12,
  },
  {
    timeline_id: "sample-tl-song-nuoc",
    name: "Lịch sử vùng sông nước",
    story_id: null,
    count: 9,
  },
  {
    timeline_id: "sample-tl-cho-noi",
    name: "Những mùa nước lớn",
    story_id: null,
    count: 4,
  },
];

export class SceneSampleStore {
  #scenes: readonly SceneItem[];
  #timelines: readonly TimelineItem[];
  #texts: Record<string, DocContent> = {};
  #added = 0;
  #notify: () => void = () => undefined;
  #subscribe = createSubscriber((update) => {
    this.#notify = update;
  });

  constructor(situation: ViewState) {
    const first = situation === "first";
    this.#scenes = first ? [] : SCENES;
    this.#timelines = first ? [] : TIMELINES;
  }

  get scenes(): readonly SceneItem[] {
    this.#subscribe();
    return this.#scenes;
  }

  get timelines(): readonly TimelineItem[] {
    this.#subscribe();
    return this.#timelines;
  }

  text(key: string): DocContent {
    const lines = LINES[key];
    return this.#texts[key] ?? (lines ? docOf(key, lines) : draftText());
  }

  keepText(key: string, content: DocContent): void {
    this.#texts[key] = content;
  }

  addScene(
    title: string,
    chapterId: string | null,
    passage: Passage | null,
  ): SceneItem {
    const scene: SceneItem = {
      scene_id: `sample-new-scene-${++this.#added}`,
      title,
      type_code: typeBefore(this.#scenes, chapterId, passage, FIRST_TYPE),
      chapter_id: chapterId,
      passage,
      fresh: true,
    };
    this.#scenes = [...this.#scenes, scene];
    this.#notify();
    return scene;
  }

  removeScene(sceneId: string): void {
    this.#scenes = this.#scenes.filter((scene) => scene.scene_id !== sceneId);
    this.#notify();
  }

  addTimeline(name: string, storyId: string | null): TimelineItem {
    const timeline: TimelineItem = {
      timeline_id: `sample-new-timeline-${++this.#added}`,
      name,
      story_id: storyId,
      count: 0,
      fresh: true,
    };
    this.#timelines = [...this.#timelines, timeline];
    this.#notify();
    return timeline;
  }

  removeTimeline(timelineId: string): void {
    this.#timelines = this.#timelines.filter(
      (timeline) => timeline.timeline_id !== timelineId,
    );
    this.#notify();
  }
}

function draftText(): DocContent {
  const draft = SAMPLE_WORKSPACE.docs.find(
    ({ title }) => title === DRAFT_TITLE,
  );
  return (draft?.content as DocContent | undefined) ?? { type: "doc" };
}

export const SAMPLE_DRAFT_TITLE = DRAFT_TITLE;

const stores: Partial<Record<"first" | "normal", SceneSampleStore>> = {};

// Cột trên ray đóng rồi mở lại, hay đổi tình huống kho, vẫn thấy cảnh vừa thêm.
export function sampleStore(situation: ViewState): SceneSampleStore {
  const key = situation === "first" ? "first" : "normal";
  return (stores[key] ??= new SceneSampleStore(key));
}

export function samplePlace(
  params: URLSearchParams,
  situation: ViewState,
  chapter: ChapterItem,
): WritingPlace {
  if (params.get("doc") === "draft") return { kind: "draft" };
  if (situation === "first") return { kind: "no_chapter" };
  return { kind: "chapter", chapter };
}
