// Timeline mẫu (phiếu P-B70), dựng từ `SAMPLE_WORKSPACE`. Bộ mẫu chỉ có Quyển 2 và hai Chương; Quyển 1, các Chương tới
// 14, sáu Arc cho đủ cách xếp, và các Timeline mà danh sách ở P-B71 mở tới ghi ngay ở đây. Thay đổi giữ trong bộ
// nhớ, tải lại trang thì về như đầu.
import { createSubscriber } from "svelte/reactivity";
import { SAMPLE_WORKSPACE } from "../../samples/workspace";
import type { ViewState } from "../../shell/view-state";
import type { ChapterId } from "../../types/gen/ChapterId";
import type { ContextId } from "../../types/gen/ContextId";
import type { VolumeId } from "../../types/gen/VolumeId";
import {
  addScene,
  archiveArc,
  archiveScene,
  readBoard,
  saveArc,
  updateScene,
  type BookScene,
  type BookState,
} from "./book";
import type { ArcChange, Board, SceneFields } from "./timeline";

type BookChapter = BookState["chapters"][number];

const story = SAMPLE_WORKSPACE.stories[0];
const otherStory = SAMPLE_WORKSPACE.stories[2];
const second = SAMPLE_WORKSPACE.volumes[0];
const [outside, open] = SAMPLE_WORKSPACE.chapters;
const mainTimeline = SAMPLE_WORKSPACE.tl_timelines[0];

const STORY_CONTEXT = story.context_id;
const LIBRARY_CONTEXT = SAMPLE_WORKSPACE.library_context_id;
const FIRST_VOLUME = "sample-volume-1" as VolumeId;
const FIRST_IN_SECOND = 7;
const MANY_CHAPTERS = 500;
const MANY_PER_VOLUME = 50;

export const STORY_TIMELINE: string = mainTimeline.timeline_id;
export const OPEN_CHAPTER: string = open.chapter_id;

const TITLES = [
  "Người về bến cũ",
  "Con đường đất đỏ",
  "Bữa cơm chiều",
  "Tiếng máy đuôi tôm",
  "Chợ sớm",
  "Mưa trên mái lá",
  "Gió đổi mùa",
  "Chiếc rương gỗ",
  "Người lái đò",
  "Đêm không trăng",
  "Lá thư gấp tư",
  open.title,
  "Con nước ròng",
  "Bờ bên kia",
];

const chapterId = (no: number): ChapterId =>
  no === 12 ? open.chapter_id : (`sample-chapter-${no}` as ChapterId);

function chapters(volumeOf: (no: number) => VolumeId): readonly BookChapter[] {
  return [
    { ...outside, volume_id: null, context_id: STORY_CONTEXT },
    ...TITLES.map((title, index) => ({
      context_id: STORY_CONTEXT,
      chapter_id: chapterId(index + 1),
      volume_id: volumeOf(index + 1),
      title,
      chapter_no: index + 1,
    })),
  ];
}

const STORY_SCENES: readonly BookScene[] = SAMPLE_WORKSPACE.tl_scenes.map(
  ({ scene_id, timeline_id, volume_id, title, summary, type_code }) => ({
    scene_id,
    timeline_id,
    // Bộ mẫu chỉ có một Quyển.
    volume_id: volume_id === null ? null : second.volume_id,
    title,
    summary,
    type_code,
  }),
);

// Các Timeline khác trong danh sách của P-B71: cùng ID, cùng số cảnh.
const OTHER_TIMELINES = [
  {
    timeline_id: "sample-tl-ben-gio",
    context_id: otherStory.context_id,
    kind: "story",
    name: otherStory.title,
    scenes: [
      "Triều lên trước giờ hẹn",
      "Chiếc ghe không người",
      "Bà Tư giữ bến",
      "Lời nhắn trên cột đèn",
      "Con nước đêm rằm",
      "Người lạ hỏi đường",
      "Mẻ lưới rách",
      "Cơn dông giữa sông",
      "Ngọn đèn chuyền tay",
      "Tiếng gọi bên cồn",
      "Bến vắng",
      "Triều rút",
    ],
  },
  {
    timeline_id: "sample-tl-song-nuoc",
    context_id: LIBRARY_CONTEXT,
    kind: "standalone",
    name: "Lịch sử vùng sông nước",
    scenes: [
      "Những nhà đầu tiên dựng bên vàm",
      "Đào con kênh thứ nhất",
      "Chợ nổi họp phiên đầu",
      "Trận lụt năm Thìn",
      "Dời đình lên gò cao",
      "Bến đò có tên",
      "Cầu gỗ thay cầu khỉ",
      "Mùa hạn mặn",
      "Con đê ngăn triều",
    ],
  },
  {
    timeline_id: "sample-tl-cho-noi",
    context_id: LIBRARY_CONTEXT,
    kind: "standalone",
    name: "Những mùa nước lớn",
    scenes: [
      "Mùa nước đầu tiên được ghi lại",
      "Nước ngập chân cầu",
      "Mùa cá linh về muộn",
      "Đỉnh lũ cao nhất",
    ],
  },
] satisfies readonly {
  timeline_id: string;
  context_id: ContextId;
  kind: "story" | "standalone";
  name: string;
  scenes: readonly string[];
}[];

const otherSceneId = (timelineId: string, index: number): string =>
  `${timelineId}-${index + 1}`;

const sceneNamed = (title: string): string =>
  STORY_SCENES.find((scene) => scene.title === title)?.scene_id ?? "";

// Đủ sáu cách xếp: hai Arc bắt đầu ở Chương, một Arc rời rạc, chỉ cảnh của Quyển, chỉ cảnh Chưa phân bổ, trống.
const STORY_ARCS: readonly (readonly [string, readonly string[]])[] = [
  ["Ngày trở về", []],
  ["Chuyện người đi biển", [sceneNamed("Tiếng còi ngoài cửa biển")]],
  ["Con nước ròng", [chapterId(13)]],
  ["Lá thư của cha", [chapterId(12), chapterId(14)]],
  ["Mùa nước nổi", [chapterId(3), chapterId(4), chapterId(5)]],
];

function normalState(
  volumeOf = (no: number) =>
    no < FIRST_IN_SECOND ? FIRST_VOLUME : second.volume_id,
): BookState {
  const storyArcs = STORY_ARCS.map(([title, targets], index) => ({
    arc_id: `sample-arc-${index + 1}`,
    title,
    targets,
  }));
  return {
    timelines: [
      {
        context_id: STORY_CONTEXT,
        timeline_id: STORY_TIMELINE,
        kind: "story",
        name: mainTimeline.name,
      },
      ...OTHER_TIMELINES.map(({ context_id, timeline_id, kind, name }) => ({
        context_id,
        timeline_id,
        kind,
        name,
      })),
    ],
    volumes: [
      { context_id: STORY_CONTEXT, volume_id: FIRST_VOLUME, title: "Quyển 1" },
      { ...second, context_id: STORY_CONTEXT },
    ],
    chapters: chapters(volumeOf),
    scenes: [
      ...STORY_SCENES,
      ...OTHER_TIMELINES.flatMap(({ timeline_id, scenes }) =>
        scenes.map((title, index) => ({
          scene_id: otherSceneId(timeline_id, index),
          timeline_id,
          volume_id: null,
          title,
          summary: null,
          type_code: null,
        })),
      ),
    ],
    arcs: [
      ...SAMPLE_WORKSPACE.tl_arcs.map(
        ({ context_id, arc_id, title, color }) => ({
          context_id,
          arc_id,
          title,
          color,
        }),
      ),
      ...storyArcs.map(({ arc_id, title }) => ({
        context_id: STORY_CONTEXT,
        arc_id,
        title,
        color: null,
      })),
      {
        context_id: LIBRARY_CONTEXT,
        arc_id: "sample-arc-shared",
        title: "Những lần dời nhà",
        color: null,
      },
    ],
    members: [
      ...SAMPLE_WORKSPACE.tl_arc_members.flatMap(
        ({ arc_id, scene_id, chapter_id }) => {
          const target = scene_id ?? chapter_id;
          return target ? [{ arc_id, target_id: target }] : [];
        },
      ),
      ...storyArcs.flatMap(({ arc_id, targets }) =>
        targets.map((target_id) => ({ arc_id, target_id })),
      ),
      // Một Arc đi qua hai Timeline độc lập: chúng dùng chung danh sách Arc.
      {
        arc_id: "sample-arc-shared",
        target_id: otherSceneId("sample-tl-song-nuoc", 4),
      },
      {
        arc_id: "sample-arc-shared",
        target_id: otherSceneId("sample-tl-cho-noi", 3),
      },
    ],
  };
}

// Truyện mới: chưa có Chương, cảnh hay Arc.
function firstState(): BookState {
  const state = normalState();
  return {
    timelines: state.timelines,
    volumes: [],
    chapters: [],
    scenes: [],
    arcs: [],
    members: [],
  };
}

function manyState(): BookState {
  const volume = (index: number) => `sample-many-volume-${index}` as VolumeId;
  return {
    ...normalState(),
    volumes: Array.from(
      { length: MANY_CHAPTERS / MANY_PER_VOLUME },
      (_, index) => ({
        context_id: STORY_CONTEXT,
        volume_id: index === 0 ? second.volume_id : volume(index + 1),
        title: `Quyển ${index + 1}`,
      }),
    ),
    chapters: Array.from({ length: MANY_CHAPTERS }, (_, index) => {
      const volumeNo = Math.floor(index / MANY_PER_VOLUME) + 1;
      return {
        context_id: STORY_CONTEXT,
        chapter_id: chapterId(index + 1),
        volume_id: volumeNo === 1 ? second.volume_id : volume(volumeNo),
        title: TITLES[index % TITLES.length],
        chapter_no: index + 1,
      };
    }),
  };
}

type SampleCase = "normal" | "first" | "many" | "interleaved";

const START: Record<SampleCase, () => BookState> = {
  normal: () => normalState(),
  first: firstState,
  many: manyState,
  // Hai Quyển xen kẽ từng Chương: thứ tự kể không theo Quyển.
  interleaved: () =>
    normalState((no) => (no % 2 === 1 ? FIRST_VOLUME : second.volume_id)),
};

export class TimelineSampleStore {
  #state: BookState;
  #added = 0;
  #notify: () => void = () => undefined;
  #subscribe = createSubscriber((update) => {
    this.#notify = update;
  });

  constructor(name: SampleCase) {
    this.#state = START[name]();
  }

  board(timelineId: string): Board | null {
    this.#subscribe();
    return readBoard(this.#state, timelineId);
  }

  // Trả về việc hoàn tác: đặt lại sổ như trước. Chỉ dùng được cho thay đổi mới nhất, đúng như thông báo.
  #apply(next: BookState): () => void {
    const previous = this.#state;
    this.#state = next;
    this.#notify();
    return () => {
      this.#state = previous;
      this.#notify();
    };
  }

  addScene(timelineId: string, fields: SceneFields) {
    const id = `sample-new-scene-${++this.#added}`;
    return {
      id,
      undo: this.#apply(addScene(this.#state, timelineId, id, fields)),
    };
  }

  updateScene(sceneId: string, fields: SceneFields): () => void {
    return this.#apply(updateScene(this.#state, sceneId, fields));
  }

  archiveScene(sceneId: string): () => void {
    return this.#apply(archiveScene(this.#state, sceneId));
  }

  saveArc(contextId: string, change: ArcChange) {
    const id = change.arc_id ?? `sample-new-arc-${++this.#added}`;
    return {
      id,
      undo: this.#apply(saveArc(this.#state, contextId, id, change)),
    };
  }

  archiveArc(arcId: string): () => void {
    return this.#apply(archiveArc(this.#state, arcId));
  }
}

const stores: Partial<Record<SampleCase, TimelineSampleStore>> = {};

// `?case=interleaved` xem hai Quyển xen kẽ; đổi tình huống kho vẫn thấy việc vừa làm.
export function sampleStore(
  params: URLSearchParams,
  situation: ViewState,
): TimelineSampleStore {
  const name: SampleCase =
    situation === "first" || situation === "many"
      ? situation
      : params.get("case") === "interleaved"
        ? "interleaved"
        : "normal";
  return (stores[name] ??= new TimelineSampleStore(name));
}
