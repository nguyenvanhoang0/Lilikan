// Giờ của cảnh trên dữ liệu mẫu (phiếu P-E23), dựng từ `SAMPLE_WORKSPACE`. Tám cảnh của bộ mẫu đều là dự kiến, mà giờ
// cuối chỉ suy được giữa các cảnh đã có bản văn, nên ở đây dựng một mạch kể riêng: bảy cảnh coi như đã viết, giữ «Chờ
// nước xuống» là dự kiến, thêm hai cảnh trùng giờ ở cuối mạch; «Chuyện cũ trong quán» cách hai cảnh đó quá ngưỡng.
// Thay đổi giữ trong bộ nhớ, tải lại trang thì về như đầu.
import { createSubscriber } from "svelte/reactivity";
import { SAMPLE_WORKSPACE } from "../../samples/workspace";
import type { ViewState } from "../../shell/view-state";
import { LUNAR_CALENDAR, endFrom, inferEnd } from "./sample-rules";
import type {
  CalendarView,
  EndResult,
  SceneMark,
  TimeChange,
  WorldScene,
} from "./world-time";

type SampleScene = Omit<WorldScene, "result">;

const PLANNED = "Chờ nước xuống";
// Ngưỡng nhảy thời gian của Truyện mẫu: 3 ngày.
const THRESHOLD = 3 * 1440;
const MANY_COUNT = 3000;

const story = SAMPLE_WORKSPACE.stories[0]?.title ?? "";
const [laterChapter, firstChapter] = SAMPLE_WORKSPACE.chapters.map(
  (chapter) => chapter.title,
);

function lunarMark(minute: number | null | undefined): SceneMark | null {
  return typeof minute === "number"
    ? { minute, calendar_id: LUNAR_CALENDAR.calendar_id }
    : null;
}

// Đánh thứ tự kể cho các cảnh đã có bản văn.
function numbered(
  scenes: readonly Omit<SampleScene, "narrative_no">[],
): SampleScene[] {
  let count = 0;
  return scenes.map((scene) => ({
    ...scene,
    narrative_no: scene.planned ? null : (count += 1),
  }));
}

function storyScenes(): SampleScene[] {
  const times = new Map(
    SAMPLE_WORKSPACE.cal_scene_times.map((row) => [row.scene_id, row]),
  );
  const own = SAMPLE_WORKSPACE.tl_scenes.map((row, index) => {
    const time = times.get(row.scene_id);
    return {
      scene_id: row.scene_id,
      title: row.title,
      place: `${story} › ${index < 6 ? firstChapter : laterChapter}`,
      planned: row.title === PLANNED,
      start: lunarMark(time?.start_world_min),
      end: lunarMark(time?.end_world_min),
    };
  });
  const together = ["Sáng trên bến", "Bên kia sông"].map((title, index) => ({
    scene_id: `world-time-together-${index + 1}`,
    title,
    place: `${story} › ${laterChapter}`,
    planned: false,
    start: { minute: 401340, calendar_id: null },
    end: null,
  }));
  return numbered([...own, ...together]);
}

// 3.000 cảnh, 2.900 cảnh có giờ: phần lớn đi tới, cứ 97 cảnh có một hồi tưởng, 12 cảnh đầu cùng một phút.
function manyScenes(): SampleScene[] {
  return numbered(
    Array.from({ length: MANY_COUNT }, (_, index) => {
      const back = index % 97 === 96 ? 40000 : 0;
      const minute =
        index < 12
          ? 0
          : Math.max(0, index * 500 + ((index * 7919) % 480) - back);
      return {
        scene_id: `world-time-many-${index + 1}`,
        title: `Cảnh ${index + 1}`,
        place: story,
        planned: false,
        start: index % 30 === 29 ? null : { minute, calendar_id: null },
        end: null,
      };
    }),
  );
}

export type WorldTimeLock = "read_only" | "off" | "no_timeline" | null;

export interface WorldTimeStore {
  readonly calendars: readonly CalendarView[];
  // Vì sao không ghi được; null là ghi được.
  readonly lock: WorldTimeLock;
  scenes(): readonly WorldScene[];
  // Cuối sẽ là gì nếu lưu giờ đầu này mà để trống cuối.
  preview(sceneId: string, start: number): EndResult | null;
  // Trả về hàm Hoàn tác, hoặc null khi không có gì đổi.
  save(sceneId: string, change: TimeChange | null): (() => void) | null;
}

function sameMark(a: SceneMark | null, b: SceneMark | null): boolean {
  return a?.minute === b?.minute && a?.calendar_id === b?.calendar_id;
}

function lockFor(situation: ViewState, sampleCase: string | null) {
  if (situation === "off") return "off";
  if (sampleCase === "no_timeline") return "no_timeline";
  return ["read_only", "busy", "locked"].includes(situation)
    ? "read_only"
    : null;
}

export function sampleStore(
  params: URLSearchParams,
  situation: ViewState,
): WorldTimeStore {
  const sampleCase = params.get("case");
  const lock = lockFor(situation, sampleCase);
  let scenes = situation === "many" ? manyScenes() : storyScenes();
  if (situation === "first")
    scenes = scenes.map((scene) => ({ ...scene, start: null, end: null }));

  let notify: () => void = () => undefined;
  const subscribe = createSubscriber((update) => {
    notify = update;
    return () => {
      notify = () => undefined;
    };
  });

  // Timeline tắt thì không suy giờ cuối (P-M89 Bất biến 12).
  const timelineOff: EndResult = {
    reason: "timeline_off",
    minute: null,
    next: null,
    threshold: null,
  };

  function resultOf(
    scene: SampleScene,
    next: SampleScene | undefined,
  ): EndResult | null {
    if (!scene.start) return null;
    if (scene.end)
      return {
        reason: "set",
        minute: scene.end.minute,
        next: null,
        threshold: null,
      };
    if (lock === "no_timeline") return timelineOff;
    return endFrom(scene, next, scene.start.minute, THRESHOLD);
  }

  // Đi ngược mạch kể để biết ngay cảnh kế, không tìm lại cho từng cảnh.
  function resolve(): WorldScene[] {
    const resolved: WorldScene[] = [];
    let next: SampleScene | undefined;
    for (const scene of scenes.toReversed()) {
      resolved.push({ ...scene, result: resultOf(scene, next) });
      if (!scene.planned) next = scene;
    }
    return resolved.reverse();
  }

  let cache: WorldScene[] | null = null;

  function put(sceneId: string, change: TimeChange | null): void {
    scenes = scenes.map((scene) =>
      scene.scene_id === sceneId
        ? { ...scene, start: change?.start ?? null, end: change?.end ?? null }
        : scene,
    );
    cache = null;
    notify();
  }

  return {
    calendars:
      sampleCase === "world_only" || lock === "off" ? [] : [LUNAR_CALENDAR],
    lock,
    scenes() {
      subscribe();
      return (cache ??= resolve());
    },
    preview: (sceneId, start) =>
      lock === "no_timeline"
        ? timelineOff
        : inferEnd(scenes, sceneId, THRESHOLD, start),
    save(sceneId, change) {
      const old = scenes.find((scene) => scene.scene_id === sceneId);
      if (!old || lock) return null;
      const { start, end } = old;
      if (
        sameMark(start, change?.start ?? null) &&
        sameMark(end, change?.end ?? null)
      )
        return null;
      put(sceneId, change);
      return () => put(sceneId, start ? { start, end } : null);
    },
  };
}
