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
  type Person,
  type Proposition,
  type PropositionFields,
  type PropositionView,
  type Scene,
  type Turn,
  type TurnFields,
} from "./propositions";
import {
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
import { storedTable } from "./sample-tables";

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

type SampleCase = "normal" | "first" | "many";

const START: Record<SampleCase, () => State> = {
  normal: () => NORMAL,
  first: () => ({ ...NORMAL, propositions: [] }),
  many: manyState,
};

function findTable(state: State, proposition: Proposition): AnswerTable {
  const { proposition_id: id, answers, participants, turns } = proposition;
  if (id === CROWD && state.crowd) return state.crowd;
  let variant = "base";
  let extra: Turn | undefined;
  if (id === POT) {
    const off = (turnId: string) =>
      turns.some(({ turn_id, hidden }) => turn_id === turnId && hidden);
    extra = turns.find(
      (turn) =>
        turn.turn_id.startsWith(ADDED_TURN) && sameTurn(turn, POT_EXTRA),
    );
    const changes = [
      off(POT_PRETEND) && "no_pretend",
      off(POT_EVIDENCE) && "no_evidence",
      extra && "extra",
      answers.some(
        ({ answer_id, is_final }) => is_final && answer_id === POT_DUNG,
      ) && "dung",
    ].filter(Boolean);
    if (changes.length) variant = changes.join("+");
  }
  return (
    storedTable(state.sources.get(id) ?? id, variant, extra?.turn_id) ?? {
      people: [...participants, READER],
      steps: [],
    }
  );
}

// Từ lượt chưa tính trở đi không còn bước nào đúng, nên bỏ hết thay vì đoán.
function readTable(state: State, proposition: Proposition): AnswerTable {
  const table = findTable(state, proposition);
  const computed = new Set(table.steps.map(({ turn_id }) => turn_id));
  const shown = proposition.turns.filter(({ hidden }) => !hidden);
  const missing = shown.findIndex(({ turn_id }) => !computed.has(turn_id));
  return missing < 0
    ? table
    : { ...table, steps: table.steps.slice(0, missing) };
}

function readView(state: State, proposition: Proposition): PropositionView {
  const pot = proposition.proposition_id === POT;
  const added = proposition.turns.filter(({ turn_id }) =>
    turn_id.startsWith(ADDED_TURN),
  );
  return {
    ...proposition,
    table: readTable(state, proposition),
    switchable: pot ? [POT_PRETEND, POT_EVIDENCE] : [],
    final_choices: pot ? [POT_WORKER, POT_DUNG] : [],
    removable: added.map(({ turn_id }) => turn_id),
    draft:
      pot && !added.some((turn) => sameTurn(turn, POT_EXTRA))
        ? POT_EXTRA
        : null,
  };
}

export class PropositionSampleStore {
  #state: State;
  #added = 0;
  #board: Board | null = null;
  #notify: () => void = () => undefined;
  #subscribe = createSubscriber((update) => {
    this.#notify = update;
  });

  constructor(name: SampleCase) {
    this.#state = START[name]();
  }

  board(): Board {
    this.#subscribe();
    this.#board ??= {
      people: this.#state.people,
      scenes,
      profiles,
      propositions: this.#state.propositions.map((item) =>
        readView(this.#state, item),
      ),
    };
    return this.#board;
  }

  // Trả về việc hoàn tác: đặt lại như trước. Chỉ dùng được cho thay đổi mới nhất, đúng như thông báo.
  #apply(propositions: readonly Proposition[]): () => void {
    const previous = this.#state;
    const set = (state: State) => {
      this.#state = state;
      this.#board = null;
      this.#notify();
    };
    set({ ...previous, propositions });
    return () => set(previous);
  }

  #change(
    id: string,
    change: (proposition: Proposition) => Partial<Proposition>,
  ): () => void {
    return this.#apply(
      this.#state.propositions.map((item) =>
        item.proposition_id === id ? { ...item, ...change(item) } : item,
      ),
    );
  }

  setTurnHidden(id: string, turnId: string, hidden: boolean): () => void {
    return this.#change(id, ({ turns }) => ({
      turns: turns.map((turn) =>
        turn.turn_id === turnId ? { ...turn, hidden } : turn,
      ),
    }));
  }

  setFinal(id: string, answerId: string): () => void {
    return this.#change(id, ({ answers }) => ({
      answers: answers.map((answer) => ({
        ...answer,
        is_final: answer.answer_id === answerId,
      })),
    }));
  }

  addTurn(id: string, fields: TurnFields) {
    const turn: Turn = {
      ...fields,
      turn_id: `${ADDED_TURN}${++this.#added}`,
      hidden: false,
      quote: null,
    };
    return {
      id: turn.turn_id,
      undo: this.#change(id, ({ turns }) => ({
        turns: insertTurn(turns, turn, scenes),
      })),
    };
  }

  removeTurn(id: string, turnId: string): () => void {
    return this.#change(id, ({ turns }) => ({
      turns: turns.filter(({ turn_id }) => turn_id !== turnId),
    }));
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
    };
    return {
      id,
      undo: this.#apply([proposition, ...this.#state.propositions]),
    };
  }
}

const stores: Partial<Record<SampleCase, PropositionSampleStore>> = {};

export function sampleStore(situation: ViewState): PropositionSampleStore {
  const name: SampleCase =
    situation === "first" || situation === "many" ? situation : "normal";
  return (stores[name] ??= new PropositionSampleStore(name));
}
