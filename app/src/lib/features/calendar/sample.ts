// Lịch mẫu của màn Bộ lịch (phiếu P-E22), dựng từ `SAMPLE_WORKSPACE`. Thay đổi giữ trong bộ nhớ, tải lại trang thì
// về như đầu. Cách đọc tại con trỏ là bảng tính sẵn, chép kết quả `from_world_min` của lõi.
import { createSubscriber } from "svelte/reactivity";
import { SAMPLE_WORKSPACE } from "../../samples/workspace";
import type { ViewState } from "../../shell/view-state";
import type { FieldError } from "../../types/gen/FieldError";
import {
  applyEdit,
  calendarErrors,
  type BasicEdit,
  type CalendarItem,
  type CursorPoint,
  type Position,
  type TemplateCode,
} from "./calendar";
import { TEMPLATES } from "./templates";

export const STORY_TITLE: string = SAMPLE_WORKSPACE.stories[0].title;

// Bảy cảnh có giờ, theo thời gian thế giới. Bảng ở `READINGS` đi theo đúng thứ tự này.
export const SAMPLE_POINTS: readonly CursorPoint[] =
  SAMPLE_WORKSPACE.cal_scene_times
    .map(({ scene_id, start_world_min }) => ({
      scene_id,
      title:
        SAMPLE_WORKSPACE.tl_scenes.find((scene) => scene.scene_id === scene_id)
          ?.title ?? "",
      world_min: start_world_min,
    }))
    .sort((a, b) => a.world_min - b.world_min);

// Con trỏ bắt đầu ở cảnh đầu tiên được gắn giờ.
export const START_SCENE: string = SAMPLE_WORKSPACE.cal_scene_times[0].scene_id;

const row = SAMPLE_WORKSPACE.cal_calendars[0];

function build(
  template_code: TemplateCode,
  name: string = row.name,
): CalendarItem {
  return {
    calendar_id: row.calendar_id,
    name,
    template_code,
    anchor: 0,
    levels: TEMPLATES[template_code],
  };
}

const MANY_LENGTHS: readonly number[] = Array.from({ length: 40 }, () => 9);
const MANY_NAME =
  "Lịch bốn mươi tuần trăng của những người chèo đò từ Bến Gió xuống tới cửa biển";
const manySegments = applyEdit(build("greg", MANY_NAME), {
  kind: "set_table",
  level_id: "thang",
  lengths: MANY_LENGTHS,
  remainder: MANY_LENGTHS.length - 1,
});

type Clock = readonly [hour: number, minute: number];
const CLOCKS: readonly Clock[] = [
  [20, 10],
  [22, 0],
  [6, 30],
  [17, 15],
  [21, 0],
  [4, 40],
  [5, 0],
];
// Đồng hồ khi một ngày có 20 giờ.
const SHORT_DAY_CLOCKS: readonly Clock[] = [
  [12, 10],
  [2, 0],
  [10, 30],
  [1, 15],
  [5, 0],
  [12, 40],
  [17, 0],
];

const dated = (
  dates: readonly (readonly [day: number, month: number])[],
  clocks: readonly Clock[] = CLOCKS,
): Position[] =>
  dates.map(([ngay, thang], index) => ({
    nam: 1,
    thang,
    ngay,
    gio: clocks[index][0],
    phut: clocks[index][1],
  }));

const counted = [209, 276, 277, 277, 277, 278, 279].map(
  (ngay, index): Position => ({ ngay, gio: CLOCKS[index][0] }),
);

// Hai lịch chỉ khác tên thì đọc cùng một vị trí, nên tên không nằm trong khóa.
const numbersOf = ({ anchor, levels }: CalendarItem): string =>
  JSON.stringify([
    anchor,
    levels.map(({ level_id, spec }) => [level_id, spec]),
  ]);

const READINGS = new Map<string, readonly Position[]>(
  (
    [
      [
        build("amduong"),
        dated([
          [3, 8],
          [11, 10],
          [12, 10],
          [12, 10],
          [12, 10],
          [13, 10],
          [14, 10],
        ]),
      ],
      [
        applyEdit(build("amduong"), {
          kind: "set_even",
          level_id: "ngay",
          n: 20,
        }),
        dated(
          [
            [15, 9],
            [8, 12],
            [8, 12],
            [9, 12],
            [9, 12],
            [9, 12],
            [10, 12],
          ],
          SHORT_DAY_CLOCKS,
        ),
      ],
      [
        { ...build("amduong"), anchor: 1_440 },
        dated([
          [2, 8],
          [10, 10],
          [11, 10],
          [11, 10],
          [11, 10],
          [12, 10],
          [13, 10],
        ]),
      ],
      [
        build("greg"),
        dated([
          [28, 7],
          [3, 10],
          [4, 10],
          [4, 10],
          [4, 10],
          [5, 10],
          [6, 10],
        ]),
      ],
      [
        manySegments,
        dated([
          [2, 24],
          [6, 31],
          [7, 31],
          [7, 31],
          [7, 31],
          [8, 31],
          [9, 31],
        ]),
      ],
      [build("ngay"), counted],
      [build("chuky"), counted],
    ] satisfies [CalendarItem, readonly Position[]][]
  ).map(([calendar, positions]) => [numbersOf(calendar), positions]),
);

// `null` khi số tác giả gõ nằm ngoài bảng: màn nói chưa tính được, không hiện số cũ.
export function readPosition(
  calendar: CalendarItem,
  point: CursorPoint,
): Position | null {
  const index = SAMPLE_POINTS.findIndex(
    ({ scene_id }) => scene_id === point.scene_id,
  );
  return READINGS.get(numbersOf(calendar))?.[index] ?? null;
}

// Cách đọc của mẫu chưa chỉnh, làm ví dụ trên thẻ chọn mẫu.
export function templatePosition(
  code: TemplateCode,
  point: CursorPoint,
): Position | null {
  return readPosition(build(code), point);
}

export class CalendarStore {
  #calendar: CalendarItem | null;
  #notify: () => void = () => undefined;
  readonly #subscribe = createSubscriber((update) => {
    this.#notify = update;
  });

  constructor(calendar: CalendarItem | null) {
    this.#calendar = calendar;
  }

  get calendar(): CalendarItem | null {
    this.#subscribe();
    return this.#calendar;
  }

  put(calendar: CalendarItem | null): void {
    this.#calendar = calendar;
    this.#notify();
  }

  create(code: TemplateCode, name: string): void {
    this.put(build(code, name));
  }

  // Như lõi: sai thì trả lỗi theo ô và lịch giữ nguyên.
  edit(edit: BasicEdit): readonly FieldError[] {
    if (!this.#calendar) return [];
    const next = applyEdit(this.#calendar, edit);
    const errors = calendarErrors(next);
    if (errors.length === 0) this.put(next);
    return errors;
  }

  // Giữ tên và neo, thay mọi phần thuộc mẫu. Trả `false` khi lịch đã đúng như mẫu.
  rebuild(template_code: TemplateCode): boolean {
    const current = this.#calendar;
    if (!current) return false;
    const next = {
      ...current,
      template_code,
      levels: TEMPLATES[template_code],
    };
    if (JSON.stringify(next) === JSON.stringify(current)) return false;
    this.put(next);
    return true;
  }
}

export function sampleStore(
  params: URLSearchParams,
  situation: ViewState,
): CalendarStore {
  if (situation === "first") return new CalendarStore(null);
  if (situation === "many") return new CalendarStore(manySegments);
  return new CalendarStore(
    build(params.get("case") === "greg" ? "greg" : "amduong"),
  );
}
