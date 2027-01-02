// Đổi dữ liệu của lõi sang hình mà màn Mệnh đề vẽ (phiếu P-E42). Hàm thuần, không gọi lệnh, không suy luật: nhãn, người sai,
// gợi ý đều chép từ kết quả của lõi.
import type { PropCell } from "../../types/gen/PropCell";
import type { PropClosingState } from "../../types/gen/PropClosingState";
import type { PropClosingSuggestion } from "../../types/gen/PropClosingSuggestion";
import type { PropHeld } from "../../types/gen/PropHeld";
import type { PropListItem } from "../../types/gen/PropListItem";
import type { PropPlace } from "../../types/gen/PropPlace";
import type { PropSubject } from "../../types/gen/PropSubject";
import type { PropTableGetRes } from "../../types/gen/PropTableGetRes";
import type { PropTurn } from "../../types/gen/PropTurn";
import type { PropTurnContent } from "../../types/gen/PropTurnContent";
import type { PropVerdict } from "../../types/gen/PropVerdict";
import type { TlNarrativeChapter } from "../../types/gen/TlNarrativeChapter";
import type {
  AnswerTable,
  Cell,
  ClosingPlace,
  ClosingState,
  ClosingSuggestion,
  Held,
  LostTurn,
  PropositionView,
  Scene,
  Turn,
  TurnFields,
  Verdict,
} from "./propositions";

// Như `READER` ở `propositions.ts`.
const READER = "reader";
// Chỗ trước mọi Chương («Nền»).
const BEFORE = "before";
// Lượt mất chỗ đứng: không có cột, hiện ở dải riêng.
const LOST = "lost";
const CHAPTER = "chapter:";

// Chữ do nơi gọi dịch, để tệp này chạy được ngoài trình duyệt.
export interface PlaceWords {
  readonly chapter: (chapter: TlNarrativeChapter) => string;
  // «Cả Chương 22, chưa gắn cảnh», dùng khi Chương đã chia cảnh.
  readonly wholeChapter: (chapter: string) => string;
  readonly before: string;
}

// ID trên màn của một chỗ. Cảnh giữ ID của nó, nên `proposition.start` và cột của bảng tra cùng một bảng.
export function placeKey(place: PropPlace): string {
  if (place.before_story) return BEFORE;
  if (place.scene_id !== null) return place.scene_id;
  return place.chapter_id === null ? LOST : CHAPTER + place.chapter_id;
}

// Các chỗ theo thứ tự kể. Chương đã chia cảnh chỉ có thêm chỗ «cả Chương» khi có mục trong `used` đang đứng ở đó.
export function scenesOf(
  chapters: readonly TlNarrativeChapter[],
  byChapter: boolean,
  used: ReadonlySet<string>,
  words: PlaceWords,
  flashbacks: ReadonlySet<string> = new Set(),
): readonly Scene[] {
  const places = chapters.flatMap((chapter, index) => {
    const label = words.chapter(chapter);
    const common = {
      chapter_no: index + 1,
      chapter_label: label,
      present: [],
    };
    const scenes = byChapter ? [] : chapter.scenes;
    const key = CHAPTER + chapter.chapter_id;
    const whole = {
      ...common,
      scene_id: key,
      label: scenes.length ? words.wholeChapter(label) : label,
      title: "",
      whole: scenes.length > 0,
      flashback: chapter.scenes.some(({ scene_id }) =>
        flashbacks.has(scene_id),
      ),
    };
    return [
      // Lõi xếp việc gắn cả Chương trước cảnh đầu.
      ...(scenes.length === 0 || used.has(key) ? [whole] : []),
      ...scenes.map(({ scene_id, number, title }) => ({
        ...common,
        scene_id,
        label: number,
        title,
        flashback: flashbacks.has(scene_id),
      })),
    ];
  });
  if (!used.has(BEFORE)) return places;
  return [
    {
      scene_id: BEFORE,
      chapter_no: 0,
      chapter_label: words.before,
      label: words.before,
      title: "",
      present: [],
    },
    ...places,
  ];
}

// Loại cảnh «Hồi tưởng» ở `danh_muc_ma.toml`.
const FLASHBACK = "flashback";

// Cảnh hồi tưởng: theo loại cảnh, hoặc giờ lùi so với cảnh có giờ liền trước.
export function flashbacksOf(
  chapters: readonly TlNarrativeChapter[],
  times: ReadonlyMap<string, number>,
): ReadonlySet<string> {
  const found = new Set<string>();
  let before = -Infinity;
  for (const { scene_id, type_code } of chapters.flatMap(
    ({ scenes }) => scenes,
  )) {
    const time = times.get(scene_id);
    if (type_code === FLASHBACK || (time !== undefined && time < before))
      found.add(scene_id);
    if (time !== undefined) before = time;
  }
  return found;
}

// Chỗ để gửi cho lõi: lõi đòi Chương kể cả khi có cảnh.
export function placeOf(
  key: string,
  chapters: readonly TlNarrativeChapter[],
): PropPlace | null {
  if (key === BEFORE)
    return { before_story: true, chapter_id: null, scene_id: null };
  const chapter = chapters.find(
    ({ chapter_id, scenes }) =>
      key === CHAPTER + chapter_id ||
      scenes.some(({ scene_id }) => scene_id === key),
  );
  if (!chapter) return null;
  const { chapter_id } = chapter;
  return {
    before_story: false,
    chapter_id,
    scene_id: key === CHAPTER + chapter_id ? null : key,
  };
}

export const subjectId = ({ profile_id }: PropSubject): string =>
  profile_id ?? READER;
export const subjectOf = (id: string): PropSubject => ({
  profile_id: id === READER ? null : id,
});

const DOUBT: Partial<Record<PropVerdict, boolean | null>> = {
  doubt_right: true,
  doubt_wrong: false,
  doubt_undetermined: null,
};

export function verdictOf(verdict: PropVerdict): Verdict {
  const doubt = DOUBT[verdict];
  return doubt === undefined
    ? (verdict as Exclude<Verdict, object>)
    : { doubt };
}

const heldOf = (held: PropHeld): Held =>
  held.kind === "answer"
    ? { answer_id: held.answer_id, negated: held.negated }
    : held.kind;

function cellOf({ verdict, held, level, basis, shown }: PropCell): Cell {
  return {
    verdict: verdictOf(verdict),
    held: heldOf(held),
    level: level ?? null,
    basis: basis ?? null,
    // Lõi chỉ gửi điều thể hiện khi khác điều tin.
    shown: heldOf(shown ?? held),
  };
}

export const tableOf = ({ people, steps }: PropTableGetRes): AnswerTable => ({
  people: people.map(subjectId),
  steps: steps.map(({ turn_id, statements, cells }) => ({
    turn_id,
    statements: statements.map(({ speaker, kind, implied }) => ({
      speaker: subjectId(speaker),
      kind,
      implied,
    })),
    cells: cells.map(cellOf),
  })),
});

export const isLost = ({ orphan_code, place }: PropTurn): boolean =>
  orphan_code !== "none" || placeKey(place) === LOST;

export const turnOf = (turn: PropTurn): Turn => ({
  turn_id: turn.turn_id,
  scene_id: placeKey(turn.place),
  kind: turn.kind,
  from: turn.from.map(subjectId),
  to: turn.to.map(({ subject, reaction }) => ({
    subject: subjectId(subject),
    reaction,
  })),
  answer: turn.answer && {
    answer_id: turn.answer.answer_id,
    negated: turn.answer_negated,
  },
  implication: turn.implication && {
    proposition_id: turn.implication.proposition_id,
    answer_id: turn.implication.answer.answer_id,
  },
  hidden: turn.hidden,
  quote: turn.quote === "" ? null : turn.quote,
  stored_scene: placeKey(turn.stored_place),
});

export const lostOf = (turn: PropTurn): LostTurn => ({
  ...turnOf(turn),
  code: turn.orphan_code,
  put_away: turn.orphan_hidden,
});

// Gửi lại một lượt đã có ở chỗ khác. Bỏ `sort` thì lượt đứng cuối chỗ mới; Hoàn tác gửi cả chỗ cũ lẫn `sort` cũ.
export const movedTo = (
  turn: PropTurn,
  place: PropPlace,
  sort?: number,
): PropTurnContent => ({
  kind: turn.kind,
  place,
  ...(sort === undefined ? {} : { sort }),
  from: turn.from,
  to: turn.to,
  answer: turn.answer && {
    answer_id: turn.answer.answer_id,
    negated: turn.answer_negated,
  },
  implication: turn.implication && {
    proposition_id: turn.implication.proposition_id,
    answer_id: turn.implication.answer.answer_id,
  },
  quote: turn.quote,
});

// `sort` bỏ trống để lõi xếp việc mới đứng cuối chỗ.
export const contentOf = (
  fields: TurnFields,
  place: PropPlace,
): PropTurnContent => ({
  kind: fields.kind,
  place,
  from: fields.from.map(subjectOf),
  to: fields.to.map(({ subject, reaction }) => ({
    subject: subjectOf(subject),
    reaction,
  })),
  answer: fields.answer && { ...fields.answer },
  implication: fields.implication && { ...fields.implication },
  quote: fields.quote ?? "",
});

export function closingOf(
  state: PropClosingState,
  scenes: readonly Scene[],
): ClosingState {
  const { placed } = state.record;
  return {
    record: placed
      ? {
          place: {
            chapter_no:
              scenes.find(
                ({ scene_id }) =>
                  scene_id === placed.scene_id ||
                  scene_id === CHAPTER + (placed.chapter_id ?? ""),
              )?.chapter_no ?? 0,
            scene_id: placed.scene_id,
          },
          kind: placed.kind,
          final_answers: placed.final_answer_ids,
          closed_utc_ms: placed.closed_utc_ms,
        }
      : "unplaced",
    ignored_turns: state.ignored_turn_ids,
    still_wrong: state.still_wrong.map(subjectId),
    reopen: state.reopen,
  };
}

// Chỗ đóng gửi cho lõi; `chapter_no` là thứ tự kể ở `scenesOf`.
export function closingPlaceOf(
  { chapter_no, scene_id }: ClosingPlace,
  chapters: readonly TlNarrativeChapter[],
) {
  const chapter = chapters.at(chapter_no - 1);
  if (chapter_no < 1 || !chapter) return null;
  return {
    chapter_id: chapter.chapter_id,
    scene_id: scene_id?.startsWith(CHAPTER) ? null : scene_id,
  };
}

export function suggestionOf(
  suggestion: PropClosingSuggestion,
): ClosingSuggestion {
  switch (suggestion.state) {
    case "close":
      return { close: suggestion.kind };
    case "open":
      return {
        open: suggestion.lacking.flatMap(({ subject, grade }) =>
          grade === "wrong" || grade === "unknown"
            ? [{ subject: subjectId(subject), grade }]
            : [],
        ),
      };
    default:
      return "unavailable";
  }
}

// Một dòng của danh sách. `order` là thứ tự trong kết quả của lõi, vốn theo giờ tạo.
export function listView(
  item: PropListItem,
  order: number,
  chapters: ReadonlyMap<
    string,
    { readonly no: number; readonly label: string }
  >,
  byChapter = false,
): PropositionView {
  const { proposition, latest_turn } = item;
  // Timeline tắt thì màn chỉ có chỗ theo Chương, còn lõi vẫn trả cảnh đang lưu.
  const held = byChapter && proposition.start.scene_id !== null;
  const participants = [
    ...new Set(
      proposition.participants
        .filter(({ role }) => role !== "subject")
        .map(({ profile_id }) => profile_id),
    ),
  ];
  return {
    proposition_id: proposition.proposition_id,
    question: proposition.question,
    status: proposition.closed ? "closed" : "open",
    created_utc_ms: order,
    start_scene_id: placeKey(
      held ? { ...proposition.start, scene_id: null } : proposition.start,
    ),
    start_held: held,
    participants,
    subjects: proposition.participants
      .filter(({ role }) => role === "subject")
      .map(({ profile_id }) => profile_id),
    note: proposition.note === "" ? null : proposition.note,
    answers: proposition.answers,
    turns: [],
    conflict_turn_id: null,
    record: null,
    summary: {
      turn_count: item.turn_count,
      places: [],
      chapters: item.chapter_ids.flatMap((id) => chapters.get(id) ?? []),
      latest: latest_turn && placeKey(latest_turn.place),
      people: new Set([...participants, ...item.people.map(subjectId), READER]),
      speakers: new Set(item.speakers.map(subjectId)),
      verdicts: new Map(
        item.marks.map(({ subject, verdict }) => [
          subjectId(subject),
          verdictOf(verdict),
        ]),
      ),
    },
    table: { people: [], steps: [] },
    switchable: [],
    final_choices: [],
    removable: [],
    draft: null,
    closing: null,
    closable: false,
  };
}

// Mệnh đề đang mở: dòng của danh sách cộng lượt, bảng và điểm đóng.
export function detailView(
  row: PropositionView,
  turns: readonly PropTurn[],
  table: PropTableGetRes,
  closing: ClosingState | null,
  sceneNames: ReadonlyMap<string, string> = new Map(),
): PropositionView {
  const shown = turns.filter((turn) => !isLost(turn)).map(turnOf);
  const ids = shown.map(({ turn_id }) => turn_id);
  return {
    ...row,
    turns: shown,
    record: closing?.record ?? null,
    table: tableOf(table),
    switchable: ids,
    removable: ids,
    final_choices: row.answers.map(({ answer_id }) => answer_id),
    closing,
    closable: true,
    lost: turns.filter(isLost).map(lostOf),
    held_scenes: new Map(
      turns.flatMap(({ turn_id, place, stored_place: { scene_id } }) =>
        place.scene_id === null && scene_id !== null
          ? [[turn_id, sceneNames.get(scene_id) ?? ""]]
          : [],
      ),
    ),
  };
}
