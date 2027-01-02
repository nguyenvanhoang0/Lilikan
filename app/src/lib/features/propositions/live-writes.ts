// Các lượt ghi sửa một mệnh đề đã tạo trên kho thật (phiếu P-F34). Mỗi việc một Hoàn tác, kể cả việc gồm nhiều lượt ghi.
import type { AppCommands } from "../../bridge/app-commands";
import { newOpId } from "../../bridge/commands";
import { isAppError } from "../../bridge/gen/commands";
import { t } from "../../i18n/translate";
import type { ContextId } from "../../types/gen/ContextId";
import type { OpId } from "../../types/gen/OpId";
import type { PropParticipant } from "../../types/gen/PropParticipant";
import type { PropPlace } from "../../types/gen/PropPlace";
import type { PropTurn } from "../../types/gen/PropTurn";
import type { PropTurnContent } from "../../types/gen/PropTurnContent";
import { answered, mayBeWritten } from "../../workspace/idea-writes";
import type { Opened } from "./live";
import { contentOf, movedTo, placeKey } from "./live-map";
import {
  DuplicateQuestion,
  type AnswerSource,
  type TurnEntry,
  type TurnFields,
} from "./propositions";

export interface Step {
  readonly run: () => Promise<unknown>;
  readonly undo: () => Promise<unknown>;
}

// Chạy lần lượt. Lỗi giữa chừng thì gỡ ngược, kể cả lượt không rõ đã vào kho chưa, rồi ném lỗi đầu. Trả hàm Hoàn tác: bấm
// lại sau khi lỗi thì làm tiếp từ bước còn dở.
export async function together(
  steps: readonly Step[],
): Promise<() => Promise<void>> {
  const done: Step[] = [];
  const back = async (): Promise<void> => {
    while (done.length > 0) {
      await answered(done[0].undo());
      done.shift();
    }
  };
  for (const step of steps) {
    done.unshift(step);
    try {
      await answered(step.run());
    } catch (cause) {
      if (!mayBeWritten(cause, false)) done.shift();
      // Gỡ không xong thì lượt đọc lại sau đó cho thấy đúng điều đang có trong kho.
      await back().catch(() => undefined);
      throw cause;
    }
  }
  return back;
}

export interface WritePort {
  readonly app: AppCommands;
  readonly current: () => Opened;
  readonly load: () => Promise<void>;
  readonly noticeOff: (cause: unknown) => void;
  readonly keyOf: (id: string) => {
    readonly context_id: ContextId;
    readonly proposition_id: string;
  };
  readonly placeName: (sceneId: string | undefined) => string;
  readonly sentPlace: (sceneId: string) => PropPlace;
  readonly send: <T>(
    content: unknown,
    run: (op: OpId) => Promise<T>,
  ) => Promise<T>;
  readonly undoable: (
    text: string,
    undo: (op: OpId) => Promise<unknown>,
    options?: { readonly undone?: string },
  ) => void;
  // Chỗ đứng trước chỗ câu hỏi đang bắt đầu.
  readonly isEarly: (id: string, sceneId: string) => boolean;
}

// `detail` là mệnh đề đã có, trừ khi lõi nói về chính lượt vừa gửi.
export function duplicateOf(cause: unknown, sent?: string): string | null {
  return isAppError(cause) &&
    cause.code === "conflict.state" &&
    cause.detail &&
    cause.detail !== sent
    ? cause.detail
    : null;
}

export function liveWrites({
  app,
  current,
  load,
  noticeOff,
  keyOf,
  placeName,
  sentPlace,
  send,
  undoable,
  isEarly,
}: WritePort) {
  async function all(
    text: string,
    steps: readonly Step[],
    undone?: string,
  ): Promise<void> {
    try {
      const back = await together(steps);
      undoable(text, back, undone === undefined ? {} : { undone });
    } catch (cause) {
      noticeOff(cause);
      // Bước gỡ có thể cũng lỗi: bảng phải theo kho.
      await load();
      throw cause;
    }
  }

  // Dời chỗ bắt đầu lên `place`, khi cần. Hoàn tác chạy sau khi các việc mới đã gỡ, vì lõi không cho dời qua một việc.
  function startStep(id: string, sceneId: string, place: PropPlace): Step[] {
    const start = current().stored.get(id)?.start;
    if (!start || !isEarly(id, sceneId)) return [];
    const target = keyOf(id);
    const set = (seen: PropPlace, to: PropPlace) => () =>
      app.propStartSet({ ...target, seen, place: to });
    return [{ run: set(start, place), undo: set(place, start) }];
  }

  async function addTurn(
    id: string,
    { fields, known }: TurnEntry,
  ): Promise<string> {
    const target = keyOf(id);
    const create = (item: TurnFields, op_id: OpId) =>
      app.propTurnCreate({
        op_id,
        ...target,
        turn: contentOf(item, sentPlace(item.scene_id)),
      });
    const first = (known ?? fields).scene_id;
    const starting = startStep(id, first, sentPlace(first));
    const text = t("propositions.toast.turn_added", {
      place: placeName(fields.scene_id),
    });
    if (!known && starting.length === 0) {
      const { turn_id } = await send([id, fields], (op) => create(fields, op));
      undoable(text, (op_id) =>
        app.propTurnRemove({ op_id, ...target, turn_id }),
      );
      await load();
      return turn_id;
    }
    // ID lượt là `op_id` của lượt tạo.
    const turn_id = newOpId();
    const turnStep = (item: TurnFields, op: OpId): Step => {
      const removeOp = newOpId();
      return {
        run: () => create(item, op),
        undo: () =>
          app.propTurnRemove({ op_id: removeOp, ...target, turn_id: op }),
      };
    };
    await all(text, [
      ...starting,
      ...(known ? [turnStep(known, newOpId())] : []),
      turnStep(fields, turn_id),
    ]);
    await load();
    return turn_id;
  }

  // Thông báo và đường về của một lượt vừa ghi lại. Timeline tắt thì lõi chỉ nhận chỗ theo Chương, nên đã dời sang Chương
  // khác thì cảnh cũ chưa gắn lại được.
  function wayBack(
    old: PropTurn,
    moved: boolean,
  ): { turn: PropTurnContent; undone?: string } {
    const { byChapter, chapters } = current();
    const scene = old.stored_place.scene_id;
    if (!byChapter || scene === null || !moved)
      return { turn: movedTo(old, old.stored_place, old.sort) };
    const title =
      chapters.flatMap(({ scenes }) => scenes).find((s) => s.scene_id === scene)
        ?.title ?? "";
    return {
      turn: movedTo(old, { ...old.stored_place, scene_id: null }, old.sort),
      undone: t("propositions.toast.undone_without_scene", {
        place: placeName(placeKey(old.place)),
        scene: title,
      }),
    };
  }

  async function editTurn(
    id: string,
    turn_id: string,
    fields: TurnFields,
  ): Promise<void> {
    const old = current().turns.get(turn_id);
    if (!old) return;
    const target = keyOf(id);
    const moved = placeKey(old.place) !== fields.scene_id;
    // Không đổi chỗ thì gửi lại đúng chỗ đang lưu, để Timeline tắt cũng không mất cảnh.
    const place = moved ? sentPlace(fields.scene_id) : old.stored_place;
    const turn = contentOf(fields, place);
    const { turn: before, undone } = wayBack(old, moved);
    const text = t("propositions.toast.turn_edited", {
      place: placeName(fields.scene_id),
    });
    const starting = startStep(id, fields.scene_id, place);
    const update = (content: PropTurnContent) => (op_id: OpId) =>
      app.propTurnUpdate({ op_id, ...target, turn_id, turn: content });
    if (starting.length === 0) {
      await send([id, turn_id, fields], update(turn));
      undoable(text, update(before), undone === undefined ? {} : { undone });
    } else {
      const [op, backOp] = [newOpId(), newOpId()];
      await all(
        text,
        [
          ...starting,
          { run: () => update(turn)(op), undo: () => update(before)(backOp) },
        ],
        undone,
      );
    }
    await load();
  }

  // Lõi đòi đủ mọi việc ở chỗ đó, gồm cả việc đang tắt.
  async function stepTurn(
    id: string,
    turn_id: string,
    by: -1 | 1,
  ): Promise<void> {
    const turns = [...current().turns.values()];
    const turn = turns.find((item) => item.turn_id === turn_id);
    if (!turn) return;
    const place = turn.stored_place;
    const before = turns
      .filter(({ stored_place }) => placeKey(stored_place) === placeKey(place))
      .map((item) => item.turn_id);
    const at = before.indexOf(turn_id);
    const other = before[at + by];
    if (other === undefined) return;
    const after = before.with(at, other).with(at + by, turn_id);
    const target = keyOf(id);
    const set = (turn_ids: string[]) => (op_id: OpId) =>
      app.propTurnOrderSet({ op_id, ...target, place, turn_ids });
    await send([id, "order", after], set(after));
    undoable(
      t(`propositions.toast.turn_${by < 0 ? "up" : "down"}`),
      set(before),
    );
    await load();
  }

  async function saveQuestion(id: string, question: string): Promise<void> {
    const target = keyOf(id);
    const before = current().stored.get(id)?.question ?? "";
    await send([id, "question", question], (op_id) =>
      app.propQuestionSet({ op_id, ...target, question }),
    ).catch((cause: unknown) => {
      const same = duplicateOf(cause, id);
      throw same === null ? cause : new DuplicateQuestion(same);
    });
    undoable(t("propositions.toast.question"), (op_id) =>
      app.propQuestionSet({ op_id, ...target, question: before }),
    );
    await load();
  }

  async function addAnswer(id: string, source: AnswerSource): Promise<void> {
    const target = keyOf(id);
    const [sent, name] =
      "text" in source
        ? [{ text: source.text }, source.text]
        : [{ profile_id: source.profile_id }, source.name];
    const { answer_id } = await send([id, "answer", sent], (op_id) =>
      app.propAnswerAdd({ op_id, ...target, ...sent }),
    );
    undoable(t("propositions.toast.answer_added", { answer: name }), (op_id) =>
      app.propAnswerRemove({ op_id, ...target, answer_id }),
    );
    await load();
  }

  async function reviseAnswer(
    id: string,
    answer_id: string,
    text: string,
  ): Promise<void> {
    const target = keyOf(id);
    const before = current()
      .stored.get(id)
      ?.answers.find((answer) => answer.answer_id === answer_id)?.text;
    if (before === undefined) return;
    const set = (value: string) => (op_id: OpId) =>
      app.propAnswerRevise({ op_id, ...target, answer_id, text: value });
    await send([id, answer_id, text], set(text));
    undoable(
      t("propositions.toast.answer_revised", { answer: text }),
      set(before),
    );
    await load();
  }

  const role = (id: string, participant: PropParticipant) => {
    const target = keyOf(id);
    const [addOp, removeOp] = [newOpId(), newOpId()];
    return {
      add: () =>
        app.propParticipantAdd({ op_id: addOp, ...target, participant }),
      remove: () =>
        app.propParticipantRemove({ op_id: removeOp, ...target, participant }),
    };
  };

  async function addPerson(id: string, profile_id: string): Promise<void> {
    const { add, remove } = role(id, { profile_id, role: "knower" });
    await all(
      t("propositions.toast.person_added", { name: nameOf(profile_id) }),
      [{ run: add, undo: remove }],
    );
    await load();
  }

  // Người có nhiều vai thì bỏ mọi vai khiến người đó đứng ở bảng; vai «hồ sơ liên quan» giữ nguyên.
  async function removePerson(id: string, profile_id: string): Promise<void> {
    const roles = (current().stored.get(id)?.participants ?? []).filter(
      (one) => one.profile_id === profile_id && one.role !== "subject",
    );
    await all(
      t("propositions.toast.person_removed", { name: nameOf(profile_id) }),
      roles.map((participant) => {
        const { add, remove } = role(id, participant);
        return { run: remove, undo: add };
      }),
    );
    await load();
  }

  const nameOf = (profileId: string): string =>
    current().board.people.find(({ id }) => id === profileId)?.name ?? "";

  return {
    addTurn,
    editTurn,
    stepTurn,
    saveQuestion,
    addAnswer,
    reviseAnswer,
    addPerson,
    removePerson,
  };
}
