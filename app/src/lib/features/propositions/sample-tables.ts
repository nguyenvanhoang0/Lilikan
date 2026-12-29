// Bảng câu trả lời tính sẵn của bản mẫu (phiếu P-E21). Tệp sinh một lần: chạy `replay` của `m06_prop/answers.rs` trên các
// lượt ở `sample-story.ts` rồi chép kết quả, không tính tay và không sửa tay. Mỗi bước là một chuỗi
// «ID lượt|một chữ cho mỗi người|người nói:loại lời nói:ngụ ý», chữ tra ở `CELLS`.
import type { AnswerTable, Cell, Statement } from "./propositions";

const CELLS: Readonly<Record<string, Cell>> = {
  a: {
    verdict: { doubt: null },
    held: { answer_id: "00000000-0000-0000-0000-0000000000e1", negated: false },
    level: "doubt",
    basis: "heard",
    shown: {
      answer_id: "00000000-0000-0000-0000-0000000000e1",
      negated: false,
    },
  },
  b: {
    verdict: "undetermined",
    held: { answer_id: "00000000-0000-0000-0000-0000000000e1", negated: false },
    level: "believe",
    basis: "self_reported",
    shown: {
      answer_id: "00000000-0000-0000-0000-0000000000e1",
      negated: false,
    },
  },
  c: {
    verdict: "undetermined",
    held: { answer_id: "00000000-0000-0000-0000-0000000000e1", negated: false },
    level: "believe",
    basis: "heard",
    shown: {
      answer_id: "00000000-0000-0000-0000-0000000000e1",
      negated: false,
    },
  },
  d: {
    verdict: "undetermined",
    held: { answer_id: "00000000-0000-0000-0000-0000000000e1", negated: false },
    level: "believe",
    basis: "self_reported",
    shown: {
      answer_id: "9bc078ca-5c93-5daf-b73d-2c2c3f117b0b",
      negated: false,
    },
  },
  e: {
    verdict: "known",
    held: "truth",
    level: "know",
    basis: "witness",
    shown: "truth",
  },
  f: {
    verdict: "unknown",
    held: "unknown",
    level: null,
    basis: null,
    shown: "unknown",
  },
  g: {
    verdict: "wrong",
    held: { answer_id: "pot-dung", negated: false },
    level: "believe",
    basis: "heard_lie",
    shown: { answer_id: "pot-dung", negated: false },
  },
  h: {
    verdict: "partial",
    held: { answer_id: "pot-dung", negated: true },
    level: "believe",
    basis: "heard",
    shown: { answer_id: "pot-dung", negated: true },
  },
  i: {
    verdict: "wrong",
    held: { answer_id: "pot-dung", negated: false },
    level: "believe",
    basis: "heard_lie",
    shown: { answer_id: "pot-minh", negated: false },
  },
  j: {
    verdict: { doubt: true },
    held: { answer_id: "pot-worker", negated: false },
    level: "doubt",
    basis: "heard",
    shown: { answer_id: "pot-worker", negated: false },
  },
  k: {
    verdict: "known",
    held: { answer_id: "pot-dung", negated: false },
    level: "believe",
    basis: "heard",
    shown: { answer_id: "pot-dung", negated: false },
  },
  l: {
    verdict: "wrong",
    held: { answer_id: "pot-dung", negated: true },
    level: "believe",
    basis: "heard_lie",
    shown: { answer_id: "pot-dung", negated: true },
  },
  m: {
    verdict: "known",
    held: { answer_id: "pot-dung", negated: false },
    level: "believe",
    basis: "heard",
    shown: { answer_id: "pot-minh", negated: false },
  },
  n: {
    verdict: { doubt: false },
    held: { answer_id: "pot-worker", negated: false },
    level: "doubt",
    basis: "heard_lie",
    shown: { answer_id: "pot-worker", negated: false },
  },
  o: {
    verdict: "unaware",
    held: "unknown",
    level: null,
    basis: null,
    shown: "unknown",
  },
  p: {
    verdict: "wrong",
    held: { answer_id: "fence-kids", negated: false },
    level: "believe",
    basis: "self_reported",
    shown: { answer_id: "fence-kids", negated: false },
  },
  q: {
    verdict: "hard_wrong",
    held: { answer_id: "fence-kids", negated: false },
    level: "hard",
    basis: "heard",
    shown: { answer_id: "fence-kids", negated: false },
  },
  r: {
    verdict: { doubt: false },
    held: { answer_id: "fence-kids", negated: false },
    level: "doubt",
    basis: "heard",
    shown: { answer_id: "fence-kids", negated: false },
  },
  s: {
    verdict: "right_for_wrong_reason",
    held: { answer_id: "fence-wind", negated: false },
    level: "believe",
    basis: "heard_lie",
    shown: { answer_id: "fence-wind", negated: false },
  },
  t: {
    verdict: "wrong",
    held: { answer_id: "ball-no", negated: false },
    level: "believe",
    basis: "heard_lie",
    shown: { answer_id: "ball-no", negated: false },
  },
  u: {
    verdict: "undetermined",
    held: { answer_id: "pay-dung", negated: false },
    level: "believe",
    basis: "self_reported",
    shown: { answer_id: "pay-dung", negated: false },
  },
  v: {
    verdict: "undetermined",
    held: { answer_id: "pay-dung", negated: true },
    level: "believe",
    basis: "self_reported",
    shown: { answer_id: "pay-dung", negated: true },
  },
  w: {
    verdict: "undetermined",
    held: { answer_id: "pay-dung", negated: true },
    level: "believe",
    basis: "heard",
    shown: { answer_id: "pay-dung", negated: true },
  },
  x: {
    verdict: { doubt: true },
    held: { answer_id: "crush-yes", negated: false },
    level: "doubt",
    basis: "witness",
    shown: { answer_id: "crush-yes", negated: false },
  },
};

interface StoredTable {
  readonly people: readonly string[];
  // Theo tổ hợp phép đổi đang bật; `base` là như lúc đầu.
  readonly steps: Readonly<Record<string, readonly string[]>>;
}

const TABLES: Readonly<Record<string, StoredTable>> = {
  "00000000-0000-0000-0000-00000000002a": {
    people: [
      "00000000-0000-0000-0000-000000000021",
      "00000000-0000-0000-0000-000000000022",
      "reader",
    ],
    steps: {
      base: [
        "00000000-0000-0000-0000-0000000000e2|abc|00000000-0000-0000-0000-000000000022:unfounded",
        "76249097-71bf-5802-aa69-5666e5f04c56|adc|",
        "74096841-cc76-5f32-be34-6c6afd9f682b|adc|00000000-0000-0000-0000-000000000022:lie",
      ],
    },
  },
  "81af8c51-1991-5185-94ff-e0b361dd58cf": {
    people: [
      "00000000-0000-0000-0000-000000000021",
      "00000000-0000-0000-0000-000000000022",
      "reader",
    ],
    steps: {
      base: ["4e29eb39-6dee-546c-8283-f990e0bff024|eff|"],
    },
  },
  "sample-proposition-pot": {
    people: [
      "sample-dung",
      "sample-lan",
      "sample-minh",
      "sample-worker",
      "sample-old-man",
      "sample-mother",
      "reader",
    ],
    steps: {
      base: [
        "sample-turn-pot-1|eeeeffe|",
        "sample-turn-pot-2|eeeegfe|sample-worker:lie",
        "sample-turn-pot-3|eeeegfe|sample-lan:honest,sample-minh:honest",
        "sample-turn-pot-4|eeeeghe|sample-dung:honest",
        "sample-turn-pot-5|eeeeghe|sample-minh:lie",
        "sample-turn-pot-6|eeeeihe|",
        "sample-turn-pot-7|eeeeehe|",
      ],
      no_evidence: [
        "sample-turn-pot-1|eeeeffe|",
        "sample-turn-pot-2|eeeegfe|sample-worker:lie",
        "sample-turn-pot-3|eeeegfe|sample-lan:honest,sample-minh:honest",
        "sample-turn-pot-4|eeeeghe|sample-dung:honest",
        "sample-turn-pot-5|eeeeghe|sample-minh:lie",
        "sample-turn-pot-6|eeeeihe|",
      ],
      no_pretend: [
        "sample-turn-pot-1|eeeeffe|",
        "sample-turn-pot-2|eeeegfe|sample-worker:lie",
        "sample-turn-pot-3|eeeegfe|sample-lan:honest,sample-minh:honest",
        "sample-turn-pot-4|eeeeghe|sample-dung:honest",
        "sample-turn-pot-5|eeeeghe|sample-minh:lie",
        "sample-turn-pot-7|eeeeehe|",
      ],
      "no_pretend+no_evidence": [
        "sample-turn-pot-1|eeeeffe|",
        "sample-turn-pot-2|eeeegfe|sample-worker:lie",
        "sample-turn-pot-3|eeeegfe|sample-lan:honest,sample-minh:honest",
        "sample-turn-pot-4|eeeeghe|sample-dung:honest",
        "sample-turn-pot-5|eeeeghe|sample-minh:lie",
      ],
      extra: [
        "sample-turn-pot-1|eeeeffe|",
        "sample-turn-pot-2|eeeegfe|sample-worker:lie",
        "sample-turn-pot-3|eeeegfe|sample-lan:honest,sample-minh:honest",
        "sample-turn-pot-4|eeeeghe|sample-dung:honest",
        "sample-turn-pot-5|eeeeghe|sample-minh:lie",
        "sample-turn-pot-6|eeeeihe|",
        "sample-turn-pot-7|eeeeehe|",
        "extra|eeeeeje|sample-lan:honest",
      ],
      "no_evidence+extra": [
        "sample-turn-pot-1|eeeeffe|",
        "sample-turn-pot-2|eeeegfe|sample-worker:lie",
        "sample-turn-pot-3|eeeegfe|sample-lan:honest,sample-minh:honest",
        "sample-turn-pot-4|eeeeghe|sample-dung:honest",
        "sample-turn-pot-5|eeeeghe|sample-minh:lie",
        "sample-turn-pot-6|eeeeihe|",
        "extra|eeeeije|sample-lan:honest",
      ],
      "no_pretend+extra": [
        "sample-turn-pot-1|eeeeffe|",
        "sample-turn-pot-2|eeeegfe|sample-worker:lie",
        "sample-turn-pot-3|eeeegfe|sample-lan:honest,sample-minh:honest",
        "sample-turn-pot-4|eeeeghe|sample-dung:honest",
        "sample-turn-pot-5|eeeeghe|sample-minh:lie",
        "sample-turn-pot-7|eeeeehe|",
        "extra|eeeeeje|sample-lan:honest",
      ],
      "no_pretend+no_evidence+extra": [
        "sample-turn-pot-1|eeeeffe|",
        "sample-turn-pot-2|eeeegfe|sample-worker:lie",
        "sample-turn-pot-3|eeeegfe|sample-lan:honest,sample-minh:honest",
        "sample-turn-pot-4|eeeeghe|sample-dung:honest",
        "sample-turn-pot-5|eeeeghe|sample-minh:lie",
        "extra|eeeegje|sample-lan:honest",
      ],
      dung: [
        "sample-turn-pot-1|eeeeffe|",
        "sample-turn-pot-2|eeeekfe|sample-worker:honest",
        "sample-turn-pot-3|eeeekfe|sample-lan:lie,sample-minh:lie",
        "sample-turn-pot-4|eeeekle|sample-dung:lie",
        "sample-turn-pot-5|eeeekle|sample-minh:lie",
        "sample-turn-pot-6|eeeemle|",
        "sample-turn-pot-7|eeeeele|",
      ],
      "no_evidence+dung": [
        "sample-turn-pot-1|eeeeffe|",
        "sample-turn-pot-2|eeeekfe|sample-worker:honest",
        "sample-turn-pot-3|eeeekfe|sample-lan:lie,sample-minh:lie",
        "sample-turn-pot-4|eeeekle|sample-dung:lie",
        "sample-turn-pot-5|eeeekle|sample-minh:lie",
        "sample-turn-pot-6|eeeemle|",
      ],
      "no_pretend+dung": [
        "sample-turn-pot-1|eeeeffe|",
        "sample-turn-pot-2|eeeekfe|sample-worker:honest",
        "sample-turn-pot-3|eeeekfe|sample-lan:lie,sample-minh:lie",
        "sample-turn-pot-4|eeeekle|sample-dung:lie",
        "sample-turn-pot-5|eeeekle|sample-minh:lie",
        "sample-turn-pot-7|eeeeele|",
      ],
      "no_pretend+no_evidence+dung": [
        "sample-turn-pot-1|eeeeffe|",
        "sample-turn-pot-2|eeeekfe|sample-worker:honest",
        "sample-turn-pot-3|eeeekfe|sample-lan:lie,sample-minh:lie",
        "sample-turn-pot-4|eeeekle|sample-dung:lie",
        "sample-turn-pot-5|eeeekle|sample-minh:lie",
      ],
      "extra+dung": [
        "sample-turn-pot-1|eeeeffe|",
        "sample-turn-pot-2|eeeekfe|sample-worker:honest",
        "sample-turn-pot-3|eeeekfe|sample-lan:lie,sample-minh:lie",
        "sample-turn-pot-4|eeeekle|sample-dung:lie",
        "sample-turn-pot-5|eeeekle|sample-minh:lie",
        "sample-turn-pot-6|eeeemle|",
        "sample-turn-pot-7|eeeeele|",
        "extra|eeeeene|sample-lan:lie",
      ],
      "no_evidence+extra+dung": [
        "sample-turn-pot-1|eeeeffe|",
        "sample-turn-pot-2|eeeekfe|sample-worker:honest",
        "sample-turn-pot-3|eeeekfe|sample-lan:lie,sample-minh:lie",
        "sample-turn-pot-4|eeeekle|sample-dung:lie",
        "sample-turn-pot-5|eeeekle|sample-minh:lie",
        "sample-turn-pot-6|eeeemle|",
        "extra|eeeemne|sample-lan:lie",
      ],
      "no_pretend+extra+dung": [
        "sample-turn-pot-1|eeeeffe|",
        "sample-turn-pot-2|eeeekfe|sample-worker:honest",
        "sample-turn-pot-3|eeeekfe|sample-lan:lie,sample-minh:lie",
        "sample-turn-pot-4|eeeekle|sample-dung:lie",
        "sample-turn-pot-5|eeeekle|sample-minh:lie",
        "sample-turn-pot-7|eeeeele|",
        "extra|eeeeene|sample-lan:lie",
      ],
      "no_pretend+no_evidence+extra+dung": [
        "sample-turn-pot-1|eeeeffe|",
        "sample-turn-pot-2|eeeekfe|sample-worker:honest",
        "sample-turn-pot-3|eeeekfe|sample-lan:lie,sample-minh:lie",
        "sample-turn-pot-4|eeeekle|sample-dung:lie",
        "sample-turn-pot-5|eeeekle|sample-minh:lie",
        "extra|eeeekne|sample-lan:lie",
      ],
    },
  },
  "sample-proposition-fence": {
    people: [
      "sample-minh",
      "sample-worker",
      "sample-old-man",
      "sample-mother",
      "sample-dung",
      "sample-lan",
      "reader",
    ],
    steps: {
      base: [
        "sample-turn-fence-1|effffof|",
        "sample-turn-fence-2|epqqfor|sample-worker:guess_wrong",
        "sample-turn-fence-3|epqqsor|sample-worker:lucky_lie",
        "sample-turn-fence-4|epqqsrr|sample-old-man:mistaken",
      ],
    },
  },
  "sample-proposition-ball": {
    people: [
      "sample-dung",
      "sample-lan",
      "sample-minh",
      "sample-worker",
      "sample-mother",
      "reader",
    ],
    steps: {
      base: ["sample-turn-ball-1|eeeefe|", "|eeeete|"],
    },
  },
  "sample-proposition-pay": {
    people: [
      "sample-old-man",
      "sample-dung",
      "sample-lan",
      "sample-minh",
      "sample-mother",
      "reader",
    ],
    steps: {
      base: [
        "sample-turn-pay-1|ufffff|sample-old-man:unfounded",
        "sample-turn-pay-2|uvffwf|sample-dung:unfounded:deceptive",
      ],
    },
  },
  "sample-proposition-crush": {
    people: ["sample-dung", "sample-minh", "reader"],
    steps: {
      base: ["sample-turn-crush-1|ffx|", "sample-turn-crush-2|fxx|"],
    },
  },
  "sample-proposition-secret": {
    people: ["sample-old-man", "sample-dung", "reader"],
    steps: {
      base: [],
    },
  },
};

// Lượt thêm có bảng sẵn mang ID này trong bảng, đổi sang ID thật khi đọc.
const EXTRA_TURN = "extra";

function statement(text: string): Statement {
  const [speaker, kind, implied = null] = text.split(":");
  return { speaker, kind, implied } as Statement;
}

export function storedTable(
  propositionId: string,
  variant: string,
  extraTurnId?: string,
): AnswerTable | undefined {
  const table = TABLES[propositionId];
  const steps = table?.steps[variant];
  return (
    steps && {
      people: table.people,
      steps: steps.map((step) => {
        const [turnId, cells, statements] = step.split("|");
        return {
          turn_id:
            turnId === EXTRA_TURN && extraTurnId ? extraTurnId : turnId || null,
          statements: statements ? statements.split(",").map(statement) : [],
          cells: [...cells].map((code) => CELLS[code]),
        };
      }),
    }
  );
}
