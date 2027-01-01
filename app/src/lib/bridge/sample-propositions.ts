// Cầu mẫu của Mệnh đề (phiếu P-E42): giữ cạnh sổ chung nên còn sau khi tải lại trang. Bảng câu trả lời ở đây chỉ đủ để thử
// màn (người nhận tin đúng điều được nghe); luật đầy đủ và bộ thử của nó ở `m06_prop`.
import type { ContextId } from "../types/gen/ContextId";
import type { PropAnswer } from "../types/gen/PropAnswer";
import type { PropCell } from "../types/gen/PropCell";
import type { PropClosingRecord } from "../types/gen/PropClosingRecord";
import type { PropListItem } from "../types/gen/PropListItem";
import type { PropPlace } from "../types/gen/PropPlace";
import type { PropSubject } from "../types/gen/PropSubject";
import type { PropTableGetRes } from "../types/gen/PropTableGetRes";
import type { PropTurn } from "../types/gen/PropTurn";
import type { PropTurnContent } from "../types/gen/PropTurnContent";
import type { PropVerdict } from "../types/gen/PropVerdict";
import type { TlNarrativeChapter } from "../types/gen/TlNarrativeChapter";
import type { WritingCommands } from "./commands";

interface SampleProposition {
  readonly context_id: ContextId;
  readonly proposition_id: string;
  question: string;
  note: string;
  readonly start: PropPlace;
  archived: boolean;
  closing: PropClosingRecord | null;
  answers: PropAnswer[];
  participants: PropListItem["proposition"]["participants"];
  turns: PropTurn[];
}

export type PropositionBook = SampleProposition[];

interface PropositionSource {
  readonly book: () => PropositionBook;
  readonly once: <T>(opId: string, run: () => T) => Promise<T>;
  readonly read: <T>(run: () => T) => Promise<T>;
  // Chương và cảnh của Truyện theo thứ tự kể; null khi không có Truyện.
  readonly narrative: (
    contextId: ContextId,
  ) => readonly TlNarrativeChapter[] | null;
  readonly timelineOn: boolean;
  readonly enabled: (contextId: ContextId) => boolean;
  readonly profileTitle: (profileId: string) => string | null;
  readonly readOnly: boolean;
  readonly fail: typeof import("./sample-commands").fail;
}

type Commands = Pick<
  WritingCommands,
  | "propAnswerFinalSet"
  | "propArchive"
  | "propClose"
  | "propClosingGet"
  | "propClosingKeep"
  | "propClosingRestore"
  | "propClosingSuggest"
  | "propCreate"
  | "propGet"
  | "propList"
  | "propNoteSet"
  | "propReopen"
  | "propRestore"
  | "propTableGet"
  | "propTurnCreate"
  | "propTurnHiddenSet"
  | "propTurnList"
  | "propTurnRemove"
  | "propTurnRestore"
>;

const WRONG: readonly PropVerdict[] = ["wrong", "hard_wrong", "doubt_wrong"];
const key = ({ profile_id }: PropSubject) => profile_id ?? "";
const samePlace = (left: PropPlace, right: PropPlace) =>
  left.scene_id === null && right.scene_id === null
    ? left.chapter_id === right.chapter_id
    : left.scene_id === right.scene_id;
// Như lõi: bỏ dấu câu cuối, khoảng trắng thừa, không phân biệt hoa thường.
const questionKey = (question: string) =>
  question
    .replace(/[\p{P}\s]+$/u, "")
    .trim()
    .split(/\s+/u)
    .join(" ")
    .normalize("NFC")
    .toLowerCase();

export function samplePropositions(source: PropositionSource): Commands {
  const { book, once, read, fail } = source;

  function check(contextId: ContextId, writing = false): void {
    if (writing && source.readOnly) fail("vault.read_only");
    if (!source.enabled(contextId)) fail("module.off");
  }

  function find(contextId: ContextId, id: string): SampleProposition {
    return (
      book().find(
        (item) => item.proposition_id === id && item.context_id === contextId,
      ) ?? fail("notfound.object")
    );
  }

  // Thứ tự kể của một chỗ: Chương, rồi việc gắn cả Chương, rồi các cảnh.
  function order(contextId: ContextId, place: PropPlace): number {
    if (place.before_story) return -1;
    const chapters = source.narrative(contextId) ?? [];
    const index = chapters.findIndex(
      ({ chapter_id, scenes }) =>
        scenes.some(({ scene_id }) => scene_id === place.scene_id) ||
        chapter_id === place.chapter_id,
    );
    const scene = chapters[index]?.scenes.findIndex(
      ({ scene_id }) => scene_id === place.scene_id,
    );
    return index * 1000 + (scene ?? -1) + 1;
  }

  const ordered = ({ context_id, turns }: SampleProposition) =>
    turns
      .map((turn) => ({
        ...turn,
        place: source.timelineOn
          ? turn.stored_place
          : { ...turn.stored_place, scene_id: null },
      }))
      .sort(
        (left, right) =>
          order(context_id, left.place) - order(context_id, right.place) ||
          left.sort - right.sort,
      );

  function verdict(item: SampleProposition, held: PropCell["held"]) {
    const finals = item.answers.filter(({ is_final }) => is_final);
    if (held.kind === "unknown") return "unknown";
    if (held.kind === "truth") return "known";
    if (finals.length === 0) return "undetermined";
    const right = finals.some(({ answer_id }) => answer_id === held.answer_id);
    return right === held.negated ? "wrong" : "known";
  }

  function table(item: SampleProposition, upTo = Infinity): PropTableGetRes {
    const turns = ordered(item).filter(
      ({ hidden, place }) => !hidden && order(item.context_id, place) <= upTo,
    );
    const people = new Map<string, PropSubject>();
    for (const { profile_id, role } of item.participants)
      if (role !== "subject") people.set(profile_id, { profile_id });
    for (const { from, to } of turns)
      for (const subject of [...from, ...to.map((entry) => entry.subject)])
        if (subject.profile_id !== null) people.set(key(subject), subject);
    people.set("", { profile_id: null });
    const held = new Map<string, PropCell>();
    return {
      people: [...people.values()],
      steps: turns.map(({ turn_id, kind, to, answer, answer_negated }) => {
        for (const { subject, reaction } of to) {
          if (reaction === "disbelieve") continue;
          const belief: PropCell["held"] = answer
            ? {
                kind: "answer",
                answer_id: answer.answer_id,
                negated: answer_negated,
              }
            : { kind: "truth" };
          const before = held.get(key(subject));
          held.set(
            key(subject),
            kind === "pretend" && before
              ? { ...before, shown: belief }
              : {
                  verdict: verdict(item, belief),
                  held: belief,
                  level: answer ? "believe" : "know",
                  basis: answer ? "heard" : "witness",
                },
          );
        }
        return {
          turn_id,
          statements: [],
          cells: [...people.keys()].map(
            (id) =>
              held.get(id) ?? {
                verdict: "unknown",
                held: { kind: "unknown" },
              },
          ),
        };
      }),
    };
  }

  const shown = (item: SampleProposition) => ({
    proposition_id: item.proposition_id,
    question: item.question,
    note: item.note,
    start: item.start,
    closed: item.closing !== null,
    answers: item.answers,
    participants: item.participants,
  });

  function refuseDuplicate(item: {
    readonly context_id: ContextId;
    readonly question: string;
    readonly proposition_id: string;
  }): void {
    const same = book().find(
      (other) =>
        !other.archived &&
        other.context_id === item.context_id &&
        other.proposition_id !== item.proposition_id &&
        questionKey(other.question) === questionKey(item.question),
    );
    if (same) fail("conflict.state", same.proposition_id);
  }

  function stored(
    item: SampleProposition,
    turn_id: string,
    turn: PropTurnContent,
  ): PropTurn {
    const peers = item.turns.filter(({ stored_place }) =>
      samePlace(stored_place, turn.place),
    );
    const answer = item.answers.find(
      ({ answer_id }) => answer_id === turn.answer?.answer_id,
    );
    return {
      turn_id,
      kind: turn.kind,
      place: turn.place,
      stored_place: turn.place,
      sort: turn.sort ?? Math.max(0, ...peers.map(({ sort }) => sort)) + 1,
      from: turn.from,
      to: turn.to,
      // Lượt giữ câu đã nói dù đáp án sửa chữ về sau.
      answer: answer
        ? {
            answer_id: answer.answer_id,
            version: answer.version,
            text: answer.text,
          }
        : null,
      answer_negated: turn.answer?.negated ?? false,
      implication: null,
      quote: turn.quote,
      hidden: false,
      orphan_code: "none",
      orphan_hidden: false,
    };
  }

  const edit = <T>(
    {
      op_id,
      context_id,
      proposition_id,
    }: {
      readonly op_id: string;
      readonly context_id: ContextId;
      readonly proposition_id: string;
    },
    run: (item: SampleProposition) => T,
  ): Promise<T> =>
    once(op_id, () => {
      check(context_id, true);
      return run(find(context_id, proposition_id));
    });

  return {
    propList: ({ context_id, closed, standing, at }) =>
      read(() => {
        check(context_id);
        const upTo = at
          ? order(context_id, {
              before_story: false,
              chapter_id: at.chapter_id,
              scene_id: at.scene_id,
            }) + (at.scene_id === null ? 999 : 0)
          : Infinity;
        return {
          propositions: book()
            .filter(
              (item) =>
                item.context_id === context_id &&
                !item.archived &&
                (closed === undefined || closed === (item.closing !== null)),
            )
            .map((item): PropListItem => {
              const counted = ordered(item).filter(({ hidden }) => !hidden);
              const latest = counted.at(-1);
              const { people, steps } = table(item, upTo);
              return {
                proposition: shown(item),
                people,
                speakers: counted.flatMap(({ from }) => from),
                turn_count: counted.length,
                chapter_ids: [
                  ...new Set(
                    counted.flatMap(({ place }) => place.chapter_id ?? []),
                  ),
                ],
                latest_turn: latest
                  ? {
                      turn_id: latest.turn_id,
                      kind: latest.kind,
                      place: latest.place,
                    }
                  : null,
                marks:
                  order(context_id, item.start) > upTo
                    ? []
                    : people.map((subject, index) => ({
                        subject,
                        verdict:
                          steps.at(-1)?.cells[index].verdict ?? "unknown",
                      })),
              };
            })
            .filter(({ marks }) => {
              if (!standing) return true;
              const mark = marks.find(
                ({ subject }) => key(subject) === key(standing.subject),
              );
              if (!mark) return false;
              return standing.standing === "wrong"
                ? WRONG.includes(mark.verdict)
                : mark.verdict === "known";
            }),
        };
      }),
    propGet: ({ context_id, proposition_id }) =>
      read(() => {
        check(context_id);
        return { proposition: shown(find(context_id, proposition_id)) };
      }),
    propTurnList: ({ context_id, proposition_id }) =>
      read(() => ({ turns: ordered(find(context_id, proposition_id)) })),
    propTableGet: ({ context_id, proposition_id }) =>
      read(() => table(find(context_id, proposition_id))),
    propCreate: (req) =>
      once(req.op_id, () => {
        const { op_id: proposition_id, context_id, question, note } = req;
        check(context_id, true);
        refuseDuplicate({ context_id, question, proposition_id });
        book().push({
          context_id,
          proposition_id,
          question,
          note,
          start: req.start,
          archived: false,
          closing: null,
          answers: req.answers.map(({ text, profile_id, is_final }, index) => ({
            answer_id: `${proposition_id}-answer-${index}`,
            text:
              text ??
              source.profileTitle(profile_id ?? "") ??
              fail("notfound.object"),
            version: 1,
            is_final,
            profile_id: profile_id ?? null,
          })),
          participants: req.participants,
          turns: [],
        });
        return { proposition_id };
      }),
    propNoteSet: (req) =>
      edit(req, (item) => {
        item.note = req.note;
        return { proposition_id: item.proposition_id };
      }),
    propArchive: (req) =>
      edit(req, (item) => {
        item.archived = true;
        return { proposition_id: item.proposition_id };
      }),
    propRestore: (req) =>
      edit(req, (item) => {
        refuseDuplicate(item);
        item.archived = false;
        return { proposition_id: item.proposition_id };
      }),
    propAnswerFinalSet: (req) =>
      edit(req, (item) => {
        item.answers = item.answers.map((answer) => ({
          ...answer,
          is_final: req.answer_ids.includes(answer.answer_id),
        }));
        return { proposition_id: item.proposition_id };
      }),
    propTurnCreate: (req) =>
      edit(req, (item) => {
        item.turns.push(stored(item, req.op_id, req.turn));
        return { turn_id: req.op_id };
      }),
    propTurnHiddenSet: (req) =>
      edit(req, (item) => {
        item.turns = item.turns.map((turn) =>
          turn.turn_id === req.turn_id ? { ...turn, hidden: req.hidden } : turn,
        );
        return { turn_id: req.turn_id };
      }),
    propTurnRemove: (req) =>
      edit(req, (item) => {
        const turn =
          item.turns.find(({ turn_id }) => turn_id === req.turn_id) ?? null;
        item.turns = item.turns.filter((other) => other !== turn);
        return { turn };
      }),
    propTurnRestore: (req) =>
      edit(req, (item) => {
        item.turns.push(req.turn);
        return { turn_id: req.turn.turn_id };
      }),
    propClosingGet: ({ context_id, proposition_id }) =>
      read(() => {
        const item = find(context_id, proposition_id);
        const { closing } = item;
        if (!closing) return { closing: null };
        const finals = item.answers.filter(({ is_final }) => is_final);
        const before = closing.placed?.final_answer_ids;
        return {
          closing: {
            record: closing,
            ignored_turn_ids: [],
            still_wrong: [],
            reopen:
              before &&
              before.join() !== finals.map((item) => item.answer_id).join()
                ? ["final_changed"]
                : [],
          },
        };
      }),
    propClosingSuggest: ({ context_id, proposition_id, count_reader }) =>
      read(() => {
        const { people, steps } = table(find(context_id, proposition_id));
        const lacking = people.flatMap((subject, index) => {
          const mark = steps.at(-1)?.cells[index].verdict ?? "unknown";
          if (mark === "known") return [];
          if (subject.profile_id === null && !count_reader) return [];
          const grade: "wrong" | "unknown" = WRONG.includes(mark)
            ? "wrong"
            : "unknown";
          return [{ subject, grade }];
        });
        return {
          suggestion: lacking.length
            ? { state: "open", lacking }
            : { state: "close", kind: "resolved" },
        };
      }),
    propClose: (req) =>
      edit(req, (item) => {
        item.closing = {
          placed: {
            ...req.at,
            kind: req.kind,
            final_answer_ids: item.answers
              .filter(({ is_final }) => is_final)
              .map(({ answer_id }) => answer_id),
            closed_utc_ms: Date.now(),
          },
        };
        return { current: item.closing };
      }),
    propReopen: (req) =>
      edit(req, (item) => {
        item.closing = null;
        return { current: null };
      }),
    propClosingKeep: (req) =>
      edit(req, (item) => {
        if (item.closing?.placed)
          item.closing = {
            placed: {
              ...item.closing.placed,
              final_answer_ids: item.answers
                .filter(({ is_final }) => is_final)
                .map(({ answer_id }) => answer_id),
            },
          };
        return { current: item.closing };
      }),
    propClosingRestore: (req) =>
      edit(req, (item) => {
        item.closing = req.previous;
        return { current: item.closing };
      }),
  };
}
