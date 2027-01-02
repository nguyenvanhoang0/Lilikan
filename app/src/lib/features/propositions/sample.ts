// Mệnh đề mẫu (phiếu P-E21): hai mệnh đề của `SAMPLE_WORKSPACE` và ví dụ chậu cây ở `sample-story.ts`. Thay đổi giữ
// trong bộ nhớ, tải lại trang thì về như đầu. Bảng câu trả lời chỉ tra ở `sample-tables.ts`, không tính ở đây.
import { createSubscriber } from "svelte/reactivity";
import { SAMPLE_WORKSPACE } from "../../samples/workspace";
import type { ViewState } from "../../shell/view-state";
import {
  insertTurn,
  READER,
  sameTurn,
  type AnswerTable,
  type Board,
  type Cell,
  type ClosingKind,
  type ClosingOptions,
  type ClosingPlace,
  type ClosingRecord,
  type ClosingState,
  type ClosingSuggestion,
  type Person,
  type Proposition,
  type PropositionFields,
  type PropositionView,
  type Scene,
  type Turn,
  type TurnFields,
} from "./propositions";
import {
  CLOSING_PROPOSITIONS,
  PEOPLE,
  POT,
  POT_DUNG,
  POT_EVIDENCE,
  POT_EXTRA,
  POT_PRETEND,
  POT_WORKER,
  PROPOSITIONS,
  SCENES,
  THINGS,
  workspaceStory,
} from "./sample-story";
import { storedClosing, storedTable } from "./sample-tables";

const MANY_PROPOSITIONS = 300;
const MANY_PEOPLE = 40;
const MANY_TURNS = 60;
const HOUR = 3_600_000;
const ADDED_TURN = "sample-new-turn-";

// Cảnh có con trỏ ở Soạn thảo, để hộp thêm mệnh đề đoán chỗ bắt đầu.
export const OPEN_SCENE = "sample-scene-22.1";

const workspace = workspaceStory(SAMPLE_WORKSPACE);
const scenes: readonly Scene[] = [...workspace.scenes, ...SCENES];
const people: readonly Person[] = [...PEOPLE, ...workspace.people];
const known = new Set(workspace.people.map(({ id }) => id));
// Hồ sơ đã gộp không còn chọn được.
const merged = new Set(
  SAMPLE_WORKSPACE.wiki_redirects.map(({ from_profile_id }) => from_profile_id),
);
const profiles: readonly Person[] = [
  ...people,
  ...THINGS,
  ...SAMPLE_WORKSPACE.wiki_profiles
    .filter(({ profile_id }) => !known.has(profile_id))
    .filter(({ profile_id }) => !merged.has(profile_id))
    .map(({ profile_id, title, summary }) => ({
      id: profile_id,
      name: title,
      note: summary,
    })),
];

interface State {
  readonly people: readonly Person[];
  readonly propositions: readonly Proposition[];
  // Mệnh đề nhân bản ở `many` dùng bảng của bản gốc.
  readonly sources: ReadonlyMap<string, string>;
  readonly crowd: AnswerTable | null;
}

const NORMAL: State = {
  people,
  propositions: [...workspace.propositions, ...PROPOSITIONS],
  sources: new Map(),
  crowd: null,
};

const CROWD = "sample-proposition-crowd";

// 40 người, 60 lượt: chỉ để xem cuộn, không theo luật nào.
function crowdOf(): {
  people: readonly Person[];
  proposition: Proposition;
  table: AnswerTable;
} {
  const crowd = Array.from({ length: MANY_PEOPLE }, (_, index) => ({
    id: `sample-villager-${index + 1}`,
    name: `Người làng ${index + 1}`,
    note: "có mặt ở hội làng",
  }));
  const turns = Array.from({ length: MANY_TURNS }, (_, index): Turn => ({
    turn_id: `sample-crowd-turn-${index + 1}`,
    scene_id: scenes[Math.floor((index * scenes.length) / MANY_TURNS)].scene_id,
    kind: "say",
    from: [crowd[index % MANY_PEOPLE].id],
    to: [
      {
        subject: crowd[(index + 1) % MANY_PEOPLE].id,
        reaction: "believe",
      },
    ],
    answer: { answer_id: "crowd-temple", negated: false },
    implication: null,
    hidden: false,
    quote: null,
  }));
  const unknown: Cell = {
    verdict: "unknown",
    held: "unknown",
    level: null,
    basis: null,
    shown: "unknown",
  };
  const held = { answer_id: "crowd-temple", negated: false };
  const told: Cell = {
    verdict: "known",
    held,
    level: "believe",
    basis: "heard",
    shown: held,
  };
  return {
    people: crowd,
    proposition: {
      proposition_id: CROWD,
      question: "Hội làng năm nay mở ở đâu?",
      status: "open",
      created_utc_ms: PROPOSITIONS[0].created_utc_ms + HOUR,
      start_scene_id: scenes[0].scene_id,
      participants: crowd.map(({ id }) => id),
      subjects: [],
      note: null,
      answers: [
        { answer_id: "crowd-temple", text: "Sân đình", is_final: true },
        { answer_id: "crowd-wharf", text: "Bến đò", is_final: false },
      ],
      turns,
      conflict_turn_id: null,
      record: null,
    },
    table: {
      people: [...crowd.map(({ id }) => id), READER],
      steps: turns.map(({ turn_id }, turn) => ({
        turn_id,
        statements: [],
        cells: Array.from({ length: MANY_PEOPLE + 1 }, (_, person) =>
          person <= turn ? told : unknown,
        ),
      })),
    },
  };
}

function manyState(): State {
  const crowd = crowdOf();
  const sources = new Map<string, string>();
  const copies = Array.from(
    { length: MANY_PROPOSITIONS - 1 },
    (_, index): Proposition => {
      const source = NORMAL.propositions[index % NORMAL.propositions.length];
      if (index < NORMAL.propositions.length) return source;
      const id = `sample-many-${index}`;
      sources.set(id, source.proposition_id);
      return {
        ...source,
        proposition_id: id,
        question: `${source.question.replace("?", "")} (${index + 1})?`,
        created_utc_ms: source.created_utc_ms - index * HOUR,
        conflict_turn_id: null,
      };
    },
  );
  return {
    people: [...people, ...crowd.people],
    propositions: [crowd.proposition, ...copies],
    sources,
    crowd: crowd.table,
  };
}

type SampleCase = "normal" | "first" | "many" | "closing";

const START: Record<SampleCase, () => State> = {
  normal: () => NORMAL,
  first: () => ({ ...NORMAL, propositions: [] }),
  many: manyState,
  closing: () => ({
    ...NORMAL,
    propositions: [...CLOSING_PROPOSITIONS, ...NORMAL.propositions],
  }),
};

const SEEDS = new Map(
  [...PROPOSITIONS, ...CLOSING_PROPOSITIONS].map((item) => [
    item.proposition_id,
    item,
  ]),
);
const CLOSABLE = new Set([
  POT,
  ...CLOSING_PROPOSITIONS.map(({ proposition_id }) => proposition_id),
]);
// Mệnh đề đóng sẵn có bảng cho cả hai đáp án, để thử «đáp án cuối đã đổi».
const RETHINKABLE = new Set(
  CLOSING_PROPOSITIONS.filter(
    ({ record }) => record !== null && record !== "unplaced",
  ).map(({ proposition_id }) => proposition_id),
);
const DEFAULT_OPTIONS: ClosingOptions = {
  count_reader: true,
  count_lucky: true,
};

const finalsOf = ({ answers }: Proposition): readonly string[] =>
  answers.filter(({ is_final }) => is_final).map(({ answer_id }) => answer_id);

const sameSet = (left: readonly string[], right: readonly string[]) =>
  left.length === right.length && left.every((id) => right.includes(id));

// Tên bảng đã sinh cho trạng thái hiện tại của một mệnh đề.
function variantOf(proposition: Proposition): {
  readonly variant: string;
  readonly extraId?: string;
} {
  const { proposition_id: id, answers, turns } = proposition;
  if (id !== POT) {
    const seed = SEEDS.get(id);
    const changed =
      seed && !sameSet(finalsOf(seed), finalsOf(proposition)) && "other";
    return { variant: changed || "base" };
  }
  const off = (turnId: string) =>
    turns.some(({ turn_id, hidden }) => turn_id === turnId && hidden);
  const extra = turns.find(
    (turn) => turn.turn_id.startsWith(ADDED_TURN) && sameTurn(turn, POT_EXTRA),
  );
  const changes = [
    off(POT_PRETEND) && "no_pretend",
    off(POT_EVIDENCE) && "no_evidence",
    extra && "extra",
    answers.some(
      ({ answer_id, is_final }) => is_final && answer_id === POT_DUNG,
    ) && "dung",
  ].filter(Boolean);
  return { variant: changes.join("+") || "base", extraId: extra?.turn_id };
}

function findTable(state: State, proposition: Proposition): AnswerTable {
  const { proposition_id: id, participants } = proposition;
  if (id === CROWD && state.crowd) return state.crowd;
  const { variant, extraId } = variantOf(proposition);
  return (
    storedTable(state.sources.get(id) ?? id, variant, extraId) ?? {
      people: [...participants, READER],
      steps: [],
    }
  );
}

const sceneOrder = (id: string) =>
  scenes.findIndex(({ scene_id }) => scene_id === id);

// Vị trí cuối còn được tính. Cả Chương thì tới cảnh cuối của Chương; -1 khi chỗ đó không còn trong truyện.
function placeOrder({ chapter_no, scene_id }: ClosingPlace): number {
  return scene_id
    ? sceneOrder(scene_id)
    : scenes.findLastIndex((scene) => scene.chapter_no === chapter_no);
}

// Lượt đang tính mà không có trong bảng đã sinh.
function uncomputed({ turns }: Proposition, table: AnswerTable) {
  const computed = new Set(table.steps.map(({ turn_id }) => turn_id));
  return turns.filter(
    ({ hidden, turn_id }) => !hidden && !computed.has(turn_id),
  );
}

// Kết quả đã sinh ở một chỗ. Trống khi có lượt chưa tính ở chỗ đó hay trước đó.
function closingAt(
  state: State,
  proposition: Proposition,
  place: ClosingPlace,
  options: ClosingOptions,
) {
  const limit = placeOrder(place);
  const missing = uncomputed(proposition, findTable(state, proposition));
  if (missing.some(({ scene_id }) => sceneOrder(scene_id) <= limit)) {
    return undefined;
  }
  const { variant, extraId } = variantOf(proposition);
  return storedClosing(
    proposition.proposition_id,
    variant,
    place,
    options,
    extraId,
  );
}

// Timeline tắt thì xét theo Chương đã lưu.
const placeRead = (place: ClosingPlace, byChapter: boolean): ClosingPlace =>
  byChapter ? { ...place, scene_id: null } : place;

function readClosing(
  state: State,
  proposition: Proposition,
  byChapter: boolean,
): ClosingState | null {
  const { record } = proposition;
  if (record === null) return null;
  if (record === "unplaced") {
    return { record, ignored_turns: [], still_wrong: [], reopen: [] };
  }
  const place = placeRead(record.place, byChapter);
  const limit = placeOrder(place);
  const lost = limit < 0;
  // Mất chỗ thì mọi lượt lại được tính, như đóng ở Chương cuối.
  const row = closingAt(
    state,
    proposition,
    lost
      ? { chapter_no: scenes[scenes.length - 1].chapter_no, scene_id: null }
      : place,
    DEFAULT_OPTIONS,
  );
  // Lượt chưa tính không có trong bảng, chỉ xét được theo chỗ kể.
  const later = lost
    ? []
    : proposition.turns
        .filter(({ hidden }) => !hidden)
        .filter(({ scene_id }) => sceneOrder(scene_id) > limit)
        .map(({ turn_id }) => turn_id);
  const missing = uncomputed(proposition, findTable(state, proposition));
  return {
    record,
    ignored_turns: row && missing.length === 0 ? row.ignored_turns : later,
    still_wrong: row?.still_wrong ?? [],
    reopen: [
      ...(sameSet(record.final_answers, finalsOf(proposition))
        ? []
        : (["final_changed"] as const)),
      ...(lost ? (["place_lost"] as const) : []),
    ],
  };
}

// Từ lượt chưa tính trở đi không còn bước nào đúng, nên bỏ hết thay vì đoán. Lượt sau điểm kết thúc cũng bỏ.
function readTable(
  state: State,
  proposition: Proposition,
  closing: ClosingState | null,
): AnswerTable {
  const table = findTable(state, proposition);
  const [first] = uncomputed(proposition, table);
  const ignored = new Set<string | null>(closing?.ignored_turns);
  const before = new Set<string | null>(
    proposition.turns
      .slice(0, first ? proposition.turns.indexOf(first) : undefined)
      .map(({ turn_id }) => turn_id),
  );
  return {
    ...table,
    steps: table.steps.filter(({ turn_id }) =>
      turn_id === null ? !first : before.has(turn_id) && !ignored.has(turn_id),
    ),
  };
}

function readView(
  state: State,
  proposition: Proposition,
  byChapter: boolean,
): PropositionView {
  const { proposition_id: id, answers, turns } = proposition;
  const pot = id === POT;
  const added = turns.filter(({ turn_id }) => turn_id.startsWith(ADDED_TURN));
  const closing = readClosing(state, proposition, byChapter);
  return {
    ...proposition,
    table: readTable(state, proposition, closing),
    switchable: pot ? [POT_PRETEND, POT_EVIDENCE] : [],
    final_choices: pot
      ? [POT_WORKER, POT_DUNG]
      : RETHINKABLE.has(id)
        ? answers.map(({ answer_id }) => answer_id)
        : [],
    removable: added.map(({ turn_id }) => turn_id),
    draft:
      pot && !added.some((turn) => sameTurn(turn, POT_EXTRA))
        ? POT_EXTRA
        : null,
    closing,
    closable: CLOSABLE.has(id),
  };
}

type Change = (proposition: Proposition) => Proposition;

export class PropositionSampleStore {
  #state: State;
  #added = 0;
  #board: { readonly byChapter: boolean; readonly value: Board } | null = null;
  #notify: () => void = () => undefined;
  #subscribe = createSubscriber((update) => {
    this.#notify = update;
  });

  constructor(name: SampleCase) {
    this.#state = START[name]();
  }

  // Timeline tắt thì chỗ đóng xét theo Chương.
  board(byChapter = false): Board {
    this.#subscribe();
    if (this.#board?.byChapter !== byChapter) {
      this.#board = {
        byChapter,
        value: {
          people: this.#state.people,
          scenes,
          profiles,
          propositions: this.#state.propositions.map((item) =>
            readView(this.#state, item, byChapter),
          ),
        },
      };
    }
    return this.#board.value;
  }

  // Gợi ý như khi chưa đóng. Trống khi bản mẫu chưa tính trạng thái này.
  suggestClosing(
    id: string,
    place: ClosingPlace,
    options: ClosingOptions,
  ): ClosingSuggestion | null {
    this.#subscribe();
    const proposition = this.#find(id);
    return (
      (proposition &&
        closingAt(this.#state, proposition, place, options)?.suggestion) ??
      null
    );
  }

  #find(id: string): Proposition | undefined {
    return this.#state.propositions.find(
      ({ proposition_id }) => proposition_id === id,
    );
  }

  #apply(
    change: (propositions: readonly Proposition[]) => readonly Proposition[],
  ): void {
    this.#state = {
      ...this.#state,
      propositions: change(this.#state.propositions),
    };
    this.#board = null;
    this.#notify();
  }

  // Trả về việc hoàn tác. Mỗi việc chỉ gỡ đúng phần nó đã đổi, việc làm sau đó vẫn giữ.
  #change(id: string, change: Change, undo: Change): () => void {
    const run = (step: Change) =>
      this.#apply((propositions) =>
        propositions.map((item) =>
          item.proposition_id === id ? step(item) : item,
        ),
      );
    run(change);
    return () => run(undo);
  }

  setTurnHidden(id: string, turnId: string, hidden: boolean): () => void {
    const set =
      (value: boolean): Change =>
      (item) => ({
        ...item,
        turns: item.turns.map((turn) =>
          turn.turn_id === turnId ? { ...turn, hidden: value } : turn,
        ),
      });
    return this.#change(id, set(hidden), set(!hidden));
  }

  setFinal(id: string, answerIds: readonly string[]): () => void {
    const set =
      (finals: readonly string[]): Change =>
      (item) => ({
        ...item,
        answers: item.answers.map((answer) => ({
          ...answer,
          is_final: finals.includes(answer.answer_id),
        })),
      });
    const before = this.#find(id);
    return this.#change(
      id,
      set(answerIds),
      set(before ? finalsOf(before) : []),
    );
  }

  addTurn(id: string, fields: TurnFields) {
    const turn: Turn = {
      ...fields,
      turn_id: `${ADDED_TURN}${++this.#added}`,
      hidden: false,
      quote: fields.quote ?? null,
    };
    return {
      id: turn.turn_id,
      undo: this.#change(
        id,
        (item) => ({ ...item, turns: insertTurn(item.turns, turn, scenes) }),
        withoutTurn(turn.turn_id),
      ),
    };
  }

  removeTurn(id: string, turnId: string): () => void {
    const before = this.#find(id)?.turns ?? [];
    const at = before.findIndex(({ turn_id }) => turn_id === turnId);
    const later = before.slice(at + 1).map(({ turn_id }) => turn_id);
    return this.#change(id, withoutTurn(turnId), (item) => {
      // Trả về đúng chỗ cũ: trước lượt từng đứng ngay sau nó.
      const next = item.turns.findIndex(({ turn_id }) =>
        later.includes(turn_id),
      );
      return {
        ...item,
        turns: item.turns.toSpliced(
          next < 0 ? item.turns.length : next,
          0,
          before[at],
        ),
      };
    });
  }

  close(id: string, place: ClosingPlace, kind: ClosingKind): () => void {
    const proposition = this.#find(id);
    return this.#record(id, {
      place,
      kind,
      final_answers: proposition ? finalsOf(proposition) : [],
      closed_utc_ms: Date.now(),
    });
  }

  reopen(id: string): () => void {
    return this.#record(id, null);
  }

  // Chỉ thay tập đáp án cuối đã lưu bằng tập hiện nay.
  keepClosed(id: string): () => void {
    const proposition = this.#find(id);
    const record = proposition?.record ?? null;
    return this.#record(
      id,
      proposition && record !== null && record !== "unplaced"
        ? { ...record, final_answers: finalsOf(proposition) }
        : record,
    );
  }

  // Hoàn tác trả nguyên bản ghi trước đó, như `restore_closing`.
  #record(id: string, record: ClosingRecord | null): () => void {
    const set =
      (value: ClosingRecord | null): Change =>
      (item) => ({
        ...item,
        status: value === null ? "open" : "closed",
        record: value,
      });
    return this.#change(id, set(record), set(this.#find(id)?.record ?? null));
  }

  create(fields: PropositionFields) {
    const id = `sample-new-proposition-${++this.#added}`;
    const latest = Math.max(
      PROPOSITIONS[0].created_utc_ms,
      ...this.#state.propositions.map(({ created_utc_ms }) => created_utc_ms),
    );
    const proposition: Proposition = {
      ...fields,
      proposition_id: id,
      status: "open",
      created_utc_ms: latest + HOUR,
      answers: fields.answers.map((answer, index) => ({
        ...answer,
        answer_id: `${id}-answer-${index + 1}`,
      })),
      turns: [],
      conflict_turn_id: null,
      record: null,
    };
    this.#apply((propositions) => [proposition, ...propositions]);
    return {
      id,
      undo: () =>
        this.#apply((propositions) =>
          propositions.filter(({ proposition_id }) => proposition_id !== id),
        ),
    };
  }
}

const withoutTurn =
  (turnId: string): Change =>
  (item) => ({
    ...item,
    turns: item.turns.filter(({ turn_id }) => turn_id !== turnId),
  });

const stores: Partial<Record<SampleCase, PropositionSampleStore>> = {};

export function sampleStore(
  situation: ViewState,
  closing: boolean,
): PropositionSampleStore {
  const name: SampleCase =
    situation === "first" || situation === "many"
      ? situation
      : closing
        ? "closing"
        : "normal";
  return (stores[name] ??= new PropositionSampleStore(name));
}
