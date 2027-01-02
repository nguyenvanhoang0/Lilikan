// Cầu mẫu của Mệnh đề (phiếu P-E42): giữ cạnh sổ chung nên còn sau khi tải lại trang. Bảng câu trả lời ở đây chỉ đủ để thử
// màn (người nhận tin hay nghi đúng điều được nghe, giữ nhiều điều theo P-G54); luật đầy đủ và bộ thử của nó ở `m06_prop`.
import type { ContextId } from "../types/gen/ContextId";
import type { LibReviewItem } from "../types/gen/LibReviewItem";
import type { PropAnswer } from "../types/gen/PropAnswer";
import type { PropBelief } from "../types/gen/PropBelief";
import type { PropCell } from "../types/gen/PropCell";
import type { PropClosingRecord } from "../types/gen/PropClosingRecord";
import type { PropListItem } from "../types/gen/PropListItem";
import type { PropPlace } from "../types/gen/PropPlace";
import type { PropStanding } from "../types/gen/PropStanding";
import type { PropSubject } from "../types/gen/PropSubject";
import type { PropTableGetRes } from "../types/gen/PropTableGetRes";
import type { PropTurn } from "../types/gen/PropTurn";
import type { PropTurnContent } from "../types/gen/PropTurnContent";
import type { PropVerdict } from "../types/gen/PropVerdict";
import type { TlNarrativeChapter } from "../types/gen/TlNarrativeChapter";
import type { VaultArchiveItem } from "../types/gen/VaultArchiveItem";
import type { WritingCommands } from "./commands";

interface SampleProposition {
  readonly context_id: ContextId;
  readonly proposition_id: string;
  question: string;
  note: string;
  readonly start: PropPlace;
  archived: boolean;
  archived_utc_ms?: number;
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
  readonly storyOf: (
    contextId: ContextId,
  ) => { readonly story_id: string; readonly title: string } | null;
  readonly readOnly: boolean;
  readonly fail: typeof import("./sample-commands").fail;
}

type Commands = Pick<
  WritingCommands,
  | "propAnswerAdd"
  | "propAnswerFinalSet"
  | "propAnswerRemove"
  | "propArchive"
  | "propChapterTurnsCount"
  | "propClose"
  | "propClosingGet"
  | "propClosingKeep"
  | "propClosingRestore"
  | "propClosingSuggest"
  | "propCreate"
  | "propGet"
  | "propList"
  | "propNoteSet"
  | "propOrphanHiddenSet"
  | "propReopen"
  | "propRestore"
  | "propTableGet"
  | "propTurnCreate"
  | "propTurnHiddenSet"
  | "propTurnList"
  | "propTurnRemove"
  | "propTurnRestore"
  | "propTurnUpdate"
>;

// Phần các cầu mẫu khác cần: hàng ở Lưu trữ, việc ở Cần xử lý, và lựa chọn ẩn lượt khi cất Chương.
interface SampleLinks {
  readonly archivedRows: () => VaultArchiveItem[];
  readonly reviews: () => LibReviewItem[];
  // Chạy trước khi Chương rời mạch kể.
  readonly leaving: (chapters: readonly string[], hide: boolean) => void;
}

const GROUPS: Readonly<Record<PropStanding, readonly PropVerdict[]>> = {
  correct: ["known", "right_for_wrong_reason"],
  partial: ["partial", "doubt_right"],
  wrong: ["wrong", "hard_wrong", "doubt_wrong"],
};

// Điều một người đang giữ: trọn sự thật, và các điều riêng.
interface Mind {
  readonly whole: boolean;
  readonly beliefs: readonly PropBelief[];
}
const affirms = ({ negated, level }: PropBelief) =>
  !negated && level !== "doubt";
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

export function samplePropositions(source: PropositionSource): {
  readonly commands: Commands;
  readonly links: SampleLinks;
} {
  const { book, once, read, fail } = source;

  // Như lõi: tắt công cụ chỉ chặn ghi, đọc vẫn được.
  function check(contextId: ContextId): void {
    if (source.readOnly) fail("vault.read_only");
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

  // Như `places.rs`: Chương đang cất, cảnh không còn, hoặc chỗ nay đứng trước chỗ bắt đầu.
  function orphanCode(
    { context_id, start }: SampleProposition,
    place: PropPlace,
  ): string {
    if (place.before_story) return "none";
    const chapter = (source.narrative(context_id) ?? []).find(
      ({ chapter_id }) => chapter_id === place.chapter_id,
    );
    if (!chapter) return "chapter_archived";
    if (
      source.timelineOn &&
      place.scene_id !== null &&
      !chapter.scenes.some(({ scene_id }) => scene_id === place.scene_id)
    )
      return "scene_deleted";
    return source.timelineOn &&
      order(context_id, place) < order(context_id, start)
      ? "scene_moved"
      : "none";
  }

  const ordered = (item: SampleProposition) =>
    item.turns
      .map((turn) => {
        const orphan_code = orphanCode(item, turn.stored_place);
        return {
          ...turn,
          place: source.timelineOn
            ? turn.stored_place
            : { ...turn.stored_place, scene_id: null },
          orphan_code,
          orphan_hidden: orphan_code !== "none" && turn.orphan_hidden,
        };
      })
      .sort(
        (left, right) =>
          order(item.context_id, left.place) -
            order(item.context_id, right.place) || left.sort - right.sort,
      );

  const finalIds = (item: SampleProposition) =>
    item.answers.flatMap(({ answer_id, is_final }) =>
      is_final ? answer_id : [],
    );

  // Như lõi: điều mới chỉ thay điều trái với nó.
  function take(
    { whole, beliefs }: Mind,
    added: readonly PropBelief[],
    finals: readonly string[],
  ): Mind {
    const single = finals.length <= 1;
    const replaces = (belief: PropBelief, old: PropBelief) =>
      belief.answer_id === old.answer_id ||
      (single &&
        ((affirms(belief) && (affirms(old) || old.level === "doubt")) ||
          (affirms(old) && belief.level === "doubt")));
    const before: readonly PropBelief[] = whole
      ? finals.map((answer_id) => ({
          answer_id,
          negated: false,
          level: "know",
          basis: "witness",
        }))
      : [];
    return {
      whole: false,
      beliefs: [
        ...[...before, ...beliefs].filter(
          (old) => !added.some((belief) => replaces(belief, old)),
        ),
        ...added,
      ],
    };
  }

  function cellOf(
    { whole, beliefs: all }: Mind,
    finals: readonly string[],
  ): PropCell {
    const answered = whole || all.some(affirms);
    const beliefs =
      finals.length <= 1 && answered ? all.filter(affirms) : [...all];
    const isRight = ({ answer_id, negated }: PropBelief) =>
      finals.includes(answer_id) !== negated;
    const doubts = beliefs.filter(({ level }) => level === "doubt");
    const rated = answered
      ? beliefs.filter(affirms)
      : doubts.length > 0
        ? doubts
        : beliefs;
    const right = rated.filter(isRight);
    const main = (answered ? right.at(-1) : undefined) ?? rated.at(-1);
    const known = whole ? finals.length : answered ? right.length : 0;
    const verdict = (): PropVerdict => {
      if (!whole && !main) return "unknown";
      if (!answered && doubts.length > 0) {
        if (finals.length === 0) return "doubt_undetermined";
        if (right.length === rated.length) return "doubt_right";
        return right.length === 0 ? "doubt_wrong" : "doubt_undetermined";
      }
      if (finals.length === 0) return "undetermined";
      if (!whole && right.length === 0) return "wrong";
      return known === finals.length && right.length === rated.length
        ? "known"
        : "partial";
    };
    return {
      verdict: verdict(),
      held: whole
        ? { kind: "truth" }
        : main
          ? {
              kind: "answer",
              answer_id: main.answer_id,
              negated: main.negated,
            }
          : { kind: "unknown" },
      beliefs,
      known_count: known,
      total_count: finals.length,
      ...(whole
        ? { level: "know", basis: "witness" }
        : main
          ? { level: main.level, basis: main.basis }
          : {}),
    };
  }

  function table(item: SampleProposition, upTo = Infinity): PropTableGetRes {
    const turns = ordered(item).filter(
      ({ hidden, place, orphan_code }) =>
        !hidden &&
        orphan_code === "none" &&
        order(item.context_id, place) <= upTo,
    );
    const people = new Map<string, PropSubject>();
    for (const { profile_id, role } of item.participants)
      if (role !== "subject") people.set(profile_id, { profile_id });
    for (const { from, to } of turns)
      for (const subject of [...from, ...to.map((entry) => entry.subject)])
        if (subject.profile_id !== null) people.set(key(subject), subject);
    people.set("", { profile_id: null });
    const finals = finalIds(item);
    const minds = new Map<string, Mind>();
    const masks = new Map<string, PropCell["held"]>();
    const cell = (id: string): PropCell => {
      const shown = masks.get(id);
      return {
        ...cellOf(minds.get(id) ?? { whole: false, beliefs: [] }, finals),
        ...(shown ? { shown } : {}),
      };
    };
    return {
      people: [...people.values()],
      steps: turns.map((turn) => {
        const { turn_id, kind, from, to, answer, answer_negated } = turn;
        if (kind === "pretend" && answer)
          for (const subject of from)
            masks.set(key(subject), {
              kind: "answer",
              answer_id: answer.answer_id,
              negated: answer_negated,
            });
        for (const { subject, reaction } of to) {
          if (reaction === "disbelieve" || kind === "pretend") continue;
          const before = minds.get(key(subject)) ?? {
            whole: false,
            beliefs: [],
          };
          const told: PropBelief[] = answer
            ? [
                {
                  answer_id: answer.answer_id,
                  negated: answer_negated,
                  level: reaction === "doubt" ? "doubt" : "believe",
                  basis: "heard",
                },
              ]
            : turn.seen_answers.map(({ answer_id }) => ({
                answer_id,
                negated: false,
                level: "know",
                basis: "witness",
              }));
          minds.set(
            key(subject),
            told.length > 0
              ? take(before, told, finals)
              : { whole: true, beliefs: [] },
          );
          masks.delete(key(subject));
        }
        return {
          turn_id,
          statements: [],
          cells: [...people.keys()].map(cell),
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
    const seen = turn.seen_answer_ids ?? [];
    if (
      seen.some((id) => item.answers.every((other) => other.answer_id !== id))
    )
      fail("input.invalid");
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
      seen_answers: item.answers.flatMap(({ answer_id, version, text }) =>
        seen.includes(answer_id) ? { answer_id, version, text } : [],
      ),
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
      check(context_id);
      return run(find(context_id, proposition_id));
    });

  const live = () => book().filter(({ archived }) => !archived);

  const links: SampleLinks = {
    archivedRows: () =>
      book().flatMap((item) => {
        const story = source.storyOf(item.context_id);
        if (!item.archived || !story) return [];
        return [
          {
            number: null,
            object_id: item.proposition_id,
            item_kind: "prop_proposition",
            title: item.question,
            scope_id: story.story_id,
            story_id: story.story_id,
            story_title: story.title,
            archived_utc_ms: item.archived_utc_ms ?? 0,
            root_id: item.proposition_id,
            volume: null,
            attached: null,
          },
        ];
      }),
    reviews: () =>
      live().flatMap((item) => {
        const story = source.storyOf(item.context_id);
        if (!story) return [];
        return ordered(item)
          .filter(
            ({ hidden, orphan_code, orphan_hidden }) =>
              !hidden && orphan_code !== "none" && !orphan_hidden,
          )
          .map(({ turn_id, orphan_code }): LibReviewItem => ({
            item_id: `${turn_id}-review`,
            item_kind: "turn_orphaned",
            source_part: "m06_prop",
            state: "open",
            payload: null,
            reason_code: orphan_code,
            scope_id: story.story_id,
            story_title: story.title,
            context_id: item.context_id,
            target_id: item.proposition_id,
            target_kind: "prop_proposition",
            target_title: item.question,
            target_presence: "active",
            created_utc_ms: Date.now(),
            resolved_utc_ms: null,
          }));
      }),
    leaving: (chapters, hide) => {
      for (const item of book())
        item.turns = item.turns.map((turn) =>
          chapters.includes(turn.stored_place.chapter_id ?? "")
            ? { ...turn, orphan_hidden: hide }
            : turn,
        );
    },
  };

  const commands: Commands = {
    propChapterTurnsCount: ({ context_id, chapter_id, volume_id }) =>
      read(() => {
        if ((chapter_id === undefined) === (volume_id === undefined))
          fail("input.invalid");
        if (!source.enabled(context_id))
          return { turn_count: 0, review_count: 0 };
        const chapters = (source.narrative(context_id) ?? [])
          .filter(
            (chapter) =>
              chapter.chapter_id === chapter_id ||
              (volume_id !== undefined && chapter.volume_id === volume_id),
          )
          .map((chapter) => chapter.chapter_id as string);
        const turns = live()
          .filter((item) => item.context_id === context_id)
          .flatMap(ordered)
          .filter(({ stored_place }) =>
            chapters.includes(stored_place.chapter_id ?? ""),
          );
        return {
          turn_count: turns.length,
          review_count: turns.filter(
            ({ hidden, orphan_code }) => !hidden && orphan_code === "none",
          ).length,
        };
      }),
    propAnswerAdd: (req) =>
      edit(req, (item) => {
        item.answers = [
          ...item.answers,
          {
            answer_id: req.op_id,
            text:
              req.text ??
              source.profileTitle(req.profile_id ?? "") ??
              fail("notfound.object"),
            version: 1,
            is_final: false,
            profile_id: req.profile_id ?? null,
          },
        ];
        return { answer_id: req.op_id };
      }),
    propAnswerRemove: (req) =>
      edit(req, (item) => {
        if (
          item.turns.some(({ answer, seen_answers }) =>
            [answer, ...seen_answers].some(
              (used) => used?.answer_id === req.answer_id,
            ),
          )
        )
          fail("conflict.state", item.proposition_id);
        item.answers = item.answers.filter(
          ({ answer_id }) => answer_id !== req.answer_id,
        );
        return { answer_id: req.answer_id };
      }),
    propOrphanHiddenSet: (req) =>
      once(req.op_id, () => {
        check(req.context_id);
        const item = book().find(({ turns }) =>
          turns.some(({ turn_id }) => turn_id === req.turn_id),
        );
        if (!item) return fail("notfound.object");
        const turn = ordered(item).find(
          ({ turn_id }) => turn_id === req.turn_id,
        );
        if (turn?.orphan_code === "none") fail("input.invalid");
        item.turns = item.turns.map((turn) =>
          turn.turn_id === req.turn_id
            ? { ...turn, orphan_hidden: req.hidden }
            : turn,
        );
        return { turn_id: req.turn_id };
      }),
    propTurnUpdate: (req) =>
      edit(req, (item) => {
        const old =
          item.turns.find(({ turn_id }) => turn_id === req.turn_id) ??
          fail("notfound.object");
        if (orphanCode(item, req.turn.place) !== "none") fail("input.invalid");
        item.turns = item.turns.filter((turn) => turn !== old);
        const same = samePlace(old.stored_place, req.turn.place);
        item.turns.push({
          ...stored(
            item,
            req.turn_id,
            same && req.turn.sort === undefined
              ? { ...req.turn, sort: old.sort }
              : req.turn,
          ),
          hidden: old.hidden,
        });
        return { turn_id: req.turn_id };
      }),
    propList: ({ context_id, closed, standing, at }) =>
      read(() => {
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
              const counted = ordered(item).filter(
                ({ hidden, orphan_code }) => !hidden && orphan_code === "none",
              );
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
                    : people.map((subject, index) => {
                        const cell = steps.at(-1)?.cells[index];
                        return {
                          subject,
                          verdict: cell?.verdict ?? "unknown",
                          known_count: cell?.known_count ?? 0,
                          total_count: finalIds(item).length,
                        };
                      }),
              };
            })
            .filter(({ marks }) => {
              if (!standing) return true;
              const mark = marks.find(
                ({ subject }) => key(subject) === key(standing.subject),
              );
              return (
                mark !== undefined &&
                GROUPS[standing.standing].includes(mark.verdict)
              );
            }),
        };
      }),
    propGet: ({ context_id, proposition_id }) =>
      read(() => {
        return { proposition: shown(find(context_id, proposition_id)) };
      }),
    propTurnList: ({ context_id, proposition_id }) =>
      read(() => ({ turns: ordered(find(context_id, proposition_id)) })),
    propTableGet: ({ context_id, proposition_id }) =>
      read(() => table(find(context_id, proposition_id))),
    propCreate: (req) =>
      once(req.op_id, () => {
        const { op_id: proposition_id, context_id, question, note } = req;
        check(context_id);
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
        item.archived_utc_ms = Date.now();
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
        // Như lõi: Chương của chỗ đóng không còn trong mạch kể.
        const lost =
          closing.placed !== null &&
          !(source.narrative(context_id) ?? []).some(
            ({ chapter_id }) => chapter_id === closing.placed?.chapter_id,
          );
        return {
          closing: {
            record: closing,
            ignored_turn_ids: [],
            still_wrong: [],
            reopen: [
              ...(before &&
              before.join() !== finals.map((item) => item.answer_id).join()
                ? (["final_changed"] as const)
                : []),
              ...(lost ? (["place_lost"] as const) : []),
            ],
          },
        };
      }),
    propClosingSuggest: ({ context_id, proposition_id, count_reader }) =>
      read(() => {
        const { people, steps } = table(find(context_id, proposition_id));
        const marks = people.flatMap((subject, index) =>
          subject.profile_id === null && !count_reader
            ? []
            : [
                {
                  subject,
                  verdict: steps.at(-1)?.cells[index].verdict ?? "unknown",
                },
              ],
        );
        const partial = marks.some(({ verdict }) =>
          GROUPS.partial.includes(verdict),
        );
        const lacking = marks
          .filter(
            ({ verdict }) =>
              !GROUPS.correct.includes(verdict) &&
              !GROUPS.partial.includes(verdict),
          )
          .map(({ subject, verdict }) => ({
            subject,
            grade: GROUPS.wrong.includes(verdict)
              ? ("wrong" as const)
              : ("unknown" as const),
          }));
        return {
          suggestion: lacking.length
            ? { state: "open", lacking }
            : { state: "close", kind: partial ? "partial" : "resolved" },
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
  return { commands, links };
}
