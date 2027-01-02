// Chữ có tham số của màn Mệnh đề (phiếu P-E21).
import { t } from "../../i18n/translate";
import type { ChoiceOption, PickerGroup } from "../../ui/overlay/choice";
import {
  isBeforeStart,
  READER,
  sameHeld,
  toldPair,
  verdictCode,
  type Board,
  type Cell,
  type ClosingPlace,
  type Column,
  type Held,
  type HistoryEntry,
  type Proposition,
  type Scene,
  type Statement,
  type Turn,
} from "./propositions";

export function personName(board: Board, id: string): string {
  if (id === READER) return t("propositions.reader");
  return (
    [...board.people, ...board.profiles].find((person) => person.id === id)
      ?.name ?? t("propositions.unknown_person")
  );
}

export function personNote(board: Board, id: string): string {
  return id === READER
    ? t("propositions.reader_note")
    : (board.people.find((person) => person.id === id)?.note ?? "");
}

const names = (board: Board, ids: readonly string[]) =>
  ids.map((id) => personName(board, id)).join(", ");

export function chapterLabel({ chapter_no, chapter_label }: Scene): string {
  return chapter_label ?? t("propositions.chapter", { chapter: chapter_no });
}

// Khi Timeline tắt, chỗ kể ghi theo Chương chứa cảnh.
export function placeLabel(scene: Scene | null, byChapter: boolean): string {
  if (!scene) return t("propositions.column.implied");
  return byChapter ? chapterLabel(scene) : scene.label;
}

export function placeTitle(scene: Scene, byChapter: boolean): string {
  if (byChapter) return chapterLabel(scene);
  // Cả Chương thì nhãn đã đủ, không có tên cảnh.
  return scene.title === ""
    ? scene.label
    : t("propositions.scene", { scene: scene.label, title: scene.title });
}

// Chỗ đóng: nhãn cảnh, hoặc Chương khi đóng ở cả Chương hay Timeline tắt.
export function closingPlaceLabel(
  board: Board,
  { chapter_no, scene_id }: ClosingPlace,
  byChapter: boolean,
): string {
  const scene = board.scenes.find((item) => item.scene_id === scene_id);
  if (scene) return placeLabel(scene, byChapter);
  const inChapter = board.scenes.find((item) => item.chapter_no === chapter_no);
  return inChapter
    ? chapterLabel(inChapter)
    : t("propositions.chapter", { chapter: chapter_no });
}

export function answerText(
  { answers }: Pick<Proposition, "answers">,
  held: Held,
): string {
  if (held === "unknown") return t("propositions.verdict.unknown");
  if (held === "truth") {
    const finals = answers.filter(({ is_final }) => is_final);
    return finals.length
      ? finals.map(({ text }) => text).join(", ")
      : t("propositions.truth.seen");
  }
  const text =
    answers.find(({ answer_id }) => answer_id === held.answer_id)?.text ?? "";
  return held.negated ? t("propositions.not", { answer: text }) : text;
}

// Thông báo sau khi đổi tập đáp án cuối.
export function finalText(
  answers: Proposition["answers"],
  finals: readonly string[],
): string {
  const chosen = answers.filter(({ answer_id }) => finals.includes(answer_id));
  return chosen.length > 0
    ? t("propositions.toast.final", {
        answer: chosen.map(({ text }) => text).join(", "),
      })
    : t("propositions.toast.final_none");
}

type Judged = Pick<Cell, "verdict">;

export function verdictLabel(cell: Judged): string {
  return t(`propositions.verdict.${verdictCode(cell.verdict)}`);
}

export function verdictSign(cell: Judged): string {
  return t(`propositions.sign.${verdictCode(cell.verdict)}`);
}

// Màu theo nhóm nhãn; chữ và ký hiệu vẫn phân biệt đủ mười một nhãn.
export function verdictTone(cell: Judged): "good" | "part" | "bad" | "none" {
  switch (verdictCode(cell.verdict)) {
    case "known":
      return "good";
    case "wrong":
    case "hard_wrong":
      return "bad";
    case "unknown":
    case "unaware":
      return "none";
    default:
      return "part";
  }
}

export function shownText(proposition: Proposition, cell: Cell): string {
  return sameHeld(cell.held, cell.shown)
    ? ""
    : t("propositions.shown", { answer: answerText(proposition, cell.shown) });
}

// Câu đủ của một ô, cho trình đọc màn hình và chú giải.
export function cellText(proposition: Proposition, cell: Cell): string {
  const verdict = verdictLabel(cell);
  const text =
    cell.held === "unknown"
      ? verdict
      : t("propositions.cell", {
          verdict,
          answer: answerText(proposition, cell.held),
        });
  const shown = shownText(proposition, cell);
  return shown ? t("propositions.cell_shown", { text, shown }) : text;
}

export function turnText(
  board: Board,
  proposition: Proposition,
  turn: Turn,
): string {
  return t(`propositions.turn.${turn.kind}`, {
    from: names(board, turn.from),
    to: names(
      board,
      turn.to.map(({ subject }) => subject),
    ),
    answer: turn.answer ? answerText(proposition, turn.answer) : "",
  });
}

// Hai lượt ghi cùng lúc ở «Người này đã biết từ trước»: mỗi lượt nói tới lượt kia.
export function pairText(
  board: Board,
  proposition: Proposition,
  turn: Turn,
  byChapter: boolean,
): string {
  const pair = toldPair(proposition.turns, turn);
  if (!pair) return "";
  const scene = board.scenes.find(
    ({ scene_id }) => scene_id === pair.turn.scene_id,
  );
  const place = scene ? placeLabel(scene, byChapter) : "";
  return pair.told
    ? t("propositions.turn.told_at", { place })
    : t("propositions.turn.known_since", {
        names: names(
          board,
          pair.turn.to.map(({ subject }) => subject),
        ),
        place,
      });
}

export function implicationText(board: Board, turn: Turn): string {
  const target = board.propositions.find(
    ({ proposition_id }) => proposition_id === turn.implication?.proposition_id,
  );
  const answer = target?.answers.find(
    ({ answer_id }) => answer_id === turn.implication?.answer_id,
  );
  return target && answer
    ? t("propositions.turn.implies", {
        question: target.question,
        answer: answer.text,
      })
    : "";
}

export function reactionTexts(board: Board, turn: Turn): readonly string[] {
  return turn.to.flatMap(({ subject, reaction }) =>
    reaction
      ? t("propositions.turn.reaction", {
          name: personName(board, subject),
          reaction: t(`propositions.reaction.${reaction}`),
        })
      : [],
  );
}

export function statementText(board: Board, statement: Statement): string {
  const kind = t(`propositions.statement.${statement.kind}`);
  return t("propositions.statement.line", {
    name: personName(board, statement.speaker),
    kind: statement.implied
      ? t("propositions.statement.with_implied", {
          kind,
          implied: t(`propositions.statement.${statement.implied}`),
        })
      : kind,
  });
}

// Vì sao câu trả lời đổi ở lượt đó, đọc từ căn cứ mà lõi ghi.
export function causeText(
  board: Board,
  { column, cell, onlyShown }: HistoryEntry,
): string {
  const { turn } = column;
  if (!turn) return t("propositions.cause.implied");
  if (onlyShown) return t("propositions.cause.pretend");
  const who = names(board, turn.from);
  if (cell.level === "hard") return t("propositions.cause.propaganda", { who });
  switch (cell.basis) {
    case "heard":
      return t("propositions.cause.heard", { who });
    case "heard_lie":
      return t("propositions.cause.heard_lie", { who });
    case "self_reported":
      return t("propositions.cause.self_reported");
    default:
      return t(`propositions.cause.${turn.kind}`, { who });
  }
}

export function columnName(column: Column, index: number): string {
  return column.turn
    ? t("propositions.column.turn", {
        no: index + 1,
        kind: t(`propositions.kind.${column.turn.kind}`),
      })
    : t("propositions.column.implied");
}

// Chỗ kể theo thứ tự kể; khi Timeline tắt thì mỗi Chương một mục. `pick` chọn cảnh đại diện của Chương.
export function placeOptions(
  scenes: readonly Scene[],
  byChapter: boolean,
  pick: "first" | "last",
): readonly ChoiceOption[] {
  const places = byChapter
    ? scenes.filter((scene, index) => {
        const neighbour = scenes[pick === "first" ? index - 1 : index + 1];
        return neighbour?.chapter_no !== scene.chapter_no;
      })
    : scenes;
  return places.map((scene) => ({
    value: scene.scene_id,
    label: placeTitle(scene, byChapter),
  }));
}

// Chỗ cho một lượt: chỗ đứng trước chỗ câu hỏi bắt đầu vẫn hiện, kèm lý do chưa chọn được.
export function turnPlaces(
  board: Board,
  { start_scene_id }: Proposition,
  byChapter: boolean,
): readonly ChoiceOption[] {
  const start = board.scenes.find(
    ({ scene_id }) => scene_id === start_scene_id,
  );
  return placeOptions(board.scenes, byChapter, "last").map((option) =>
    start &&
    isBeforeStart(board.scenes, option.value, start_scene_id, byChapter)
      ? {
          ...option,
          description: t("propositions.new_turn.before_start", {
            chapter: chapterLabel(start),
          }),
        }
      : option,
  );
}

export function placeOption(
  scenes: readonly Scene[],
  sceneId: string,
  options: readonly ChoiceOption[],
): string {
  if (options.some(({ value }) => value === sceneId)) return sceneId;
  const chapter = (id: string) =>
    scenes.find(({ scene_id }) => scene_id === id)?.chapter_no;
  return (
    options.find(({ value }) => chapter(value) === chapter(sceneId))?.value ??
    ""
  );
}

// Người có mặt ở cảnh lên đầu (A12).
export function peopleGroups(
  board: Board,
  scene: Scene | undefined,
  withReader: boolean,
): readonly PickerGroup[] {
  const present = new Set(scene?.present);
  const option = (id: string) => ({
    value: id,
    label: personName(board, id),
    description: personNote(board, id),
  });
  const ids = board.people.map(({ id }) => id);
  return [
    {
      title: t("propositions.people.present"),
      options: [
        ...ids.filter((id) => present.has(id)),
        ...(withReader ? [READER] : []),
      ].map(option),
    },
    {
      title: t("propositions.people.others"),
      options: ids.filter((id) => !present.has(id)).map(option),
    },
  ].filter(({ options }) => options.length > 0);
}
