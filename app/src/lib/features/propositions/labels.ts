// Chữ có tham số của màn Mệnh đề (phiếu P-E21).
import { t } from "../../i18n/translate";
import type { ChoiceOption, PickerGroup } from "../../ui/overlay/choice";
import {
  isBeforeStart,
  READER,
  sameHeld,
  verdictCode,
  type Board,
  type Cell,
  type ClosingPlace,
  type Column,
  type Held,
  type HistoryEntry,
  type Proposition,
  type Scene,
  type SpokenAnswer,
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

// Mọi điều đang giữ trong lòng, theo thứ tự đáp án: «Dì Tư · tin nhầm Bác Ba», «Minh · đã loại Dũng». Điều nghi chỉ thêm
// chữ «nghi» khi ô không mang nhãn nghi.
export function heldText(proposition: Proposition, cell: Cell): string {
  const { beliefs = [], held } = cell;
  const extra = held === "truth" ? 0 : 1;
  if (beliefs.length <= extra) return answerText(proposition, held);
  const finals = new Set(
    proposition.answers.flatMap(({ answer_id, is_final }) =>
      is_final ? answer_id : [],
    ),
  );
  const order = new Map(
    proposition.answers.map(({ answer_id }, index) => [answer_id, index]),
  );
  const ordered = [...beliefs].sort(
    (left, right) =>
      (order.get(left.answer_id) ?? 0) - (order.get(right.answer_id) ?? 0),
  );
  const list = (found: readonly SpokenAnswer[]) =>
    found
      .map(({ answer_id }) =>
        answerText(proposition, { answer_id, negated: false }),
      )
      .join(", ");
  const doubts = ordered.filter(({ level }) => level === "doubt");
  const sure = ordered.filter(({ level }) => level !== "doubt");
  const named = sure.filter(({ negated }) => !negated);
  const excluded = sure.filter(({ negated }) => negated);
  const right = named.filter(({ answer_id }) => finals.has(answer_id));
  const astray = named.filter(({ answer_id }) => !finals.has(answer_id));
  const answered = held === "truth" || right.length > 0;
  const suspected = doubts.map((doubt) => answerText(proposition, doubt));
  const parts = [
    held === "truth" ? answerText(proposition, held) : list(right),
    astray.length > 0 && answered
      ? t("propositions.held.astray", { answers: list(astray) })
      : list(astray),
    suspected.length > 0 && (answered || astray.length > 0)
      ? t("propositions.held.doubt", { answers: suspected.join(", ") })
      : suspected.join(", "),
  ].filter(Boolean);
  if (excluded.length > 0)
    parts.push(
      parts.length > 0
        ? t("propositions.held.excluded", { answers: list(excluded) })
        : t("propositions.not", { answer: list(excluded) }),
    );
  return parts.join(" · ");
}

type Judged = Pick<Cell, "verdict" | "score">;

// Nhiều đáp án cuối mà mới biết một số thì nói rõ bao nhiêu: «Biết một phần (1 trên 2)».
export function verdictLabel({ verdict, score }: Judged): string {
  const label = t(`propositions.verdict.${verdictCode(verdict)}`);
  return score && score.known > 0 && score.known < score.total
    ? t("propositions.verdict.counted", {
        verdict: label,
        known: score.known,
        total: score.total,
      })
    : label;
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
  return !(cell.pretends ?? !sameHeld(cell.held, cell.shown))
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
          answer: heldText(proposition, cell),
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

// Lượt chứng kiến chỉ thấy một số đáp án; trống khi thấy đủ.
export function seenText(proposition: Proposition, { seen }: Turn): string {
  return seen
    ? t("propositions.turn.seen", {
        answers: seen
          .map((answer_id) =>
            answerText(proposition, { answer_id, negated: false }),
          )
          .join(", "),
      })
    : "";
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
  { column, source, onlyShown }: HistoryEntry,
): string {
  const { turn } = column;
  if (!turn) return t("propositions.cause.implied");
  if (onlyShown) return t("propositions.cause.pretend");
  const who = names(board, turn.from);
  if (source.level === "hard")
    return t("propositions.cause.propaganda", { who });
  switch (source.basis) {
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
