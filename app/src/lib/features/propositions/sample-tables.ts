// Bảng câu trả lời tính sẵn của bản mẫu (phiếu P-E21). Tệp sinh một lần: chạy `replay` của `m06_prop/answers.rs` trên các
// lượt ở `sample-story.ts` rồi chép kết quả, không tính tay và không sửa tay. Mỗi bước là một chuỗi
// «ID lượt|một chữ cho mỗi người|người nói:loại lời nói:ngụ ý», chữ tra ở `CELLS`.
import type {
  AnswerTable,
  Cell,
  ClosingOptions,
  ClosingPlace,
  ClosingState,
  ClosingSuggestion,
  Lacking,
  Statement,
} from "./propositions";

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
  y: {
    basis: "heard",
    held: {
      answer_id: "bike-minh",
      negated: false,
    },
    level: "believe",
    shown: {
      answer_id: "bike-minh",
      negated: false,
    },
    verdict: "known",
  },
  z: {
    basis: "heard",
    held: {
      answer_id: "sapling-dung",
      negated: true,
    },
    level: "believe",
    shown: {
      answer_id: "sapling-dung",
      negated: true,
    },
    verdict: "partial",
  },
  A: {
    basis: "self_reported",
    held: {
      answer_id: "umbrella-shop",
      negated: false,
    },
    level: "believe",
    shown: {
      answer_id: "umbrella-shop",
      negated: false,
    },
    verdict: "known",
  },
  B: {
    basis: "heard_lie",
    held: {
      answer_id: "umbrella-shop",
      negated: false,
    },
    level: "believe",
    shown: {
      answer_id: "umbrella-shop",
      negated: false,
    },
    verdict: "right_for_wrong_reason",
  },
  C: {
    basis: "heard_lie",
    held: {
      answer_id: "football-dung",
      negated: false,
    },
    level: "believe",
    shown: {
      answer_id: "football-dung",
      negated: false,
    },
    verdict: "wrong",
  },
  D: {
    basis: "heard",
    held: {
      answer_id: "football-dung",
      negated: false,
    },
    level: "believe",
    shown: {
      answer_id: "football-dung",
      negated: false,
    },
    verdict: "wrong",
  },
  E: {
    basis: "heard",
    held: {
      answer_id: "football-dung",
      negated: false,
    },
    level: "believe",
    shown: {
      answer_id: "football-dung",
      negated: false,
    },
    verdict: "known",
  },
  F: {
    basis: "heard",
    held: {
      answer_id: "watering-mother",
      negated: false,
    },
    level: "believe",
    shown: {
      answer_id: "watering-mother",
      negated: false,
    },
    verdict: "known",
  },
  G: {
    basis: "heard_lie",
    held: {
      answer_id: "watering-mother",
      negated: false,
    },
    level: "believe",
    shown: {
      answer_id: "watering-mother",
      negated: false,
    },
    verdict: "wrong",
  },
  H: {
    basis: "heard",
    held: {
      answer_id: "watering-mother",
      negated: false,
    },
    level: "believe",
    shown: {
      answer_id: "watering-mother",
      negated: false,
    },
    verdict: "wrong",
  },
  I: {
    basis: "heard",
    held: {
      answer_id: "knock-minh",
      negated: false,
    },
    level: "believe",
    shown: {
      answer_id: "knock-minh",
      negated: false,
    },
    verdict: "known",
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
  "sample-proposition-bike": {
    people: ["sample-lan", "sample-minh", "reader"],
    steps: {
      base: [
        "sample-turn-bike-1|fef|",
        "sample-turn-bike-2|yef|sample-minh:honest",
        "sample-turn-bike-3|yee|",
        "sample-turn-bike-4|yee|sample-lan:honest",
      ],
    },
  },
  "sample-proposition-sapling": {
    people: ["sample-lan", "sample-old-man", "reader"],
    steps: {
      base: [
        "sample-turn-sapling-1|efe|",
        "sample-turn-sapling-2|eze|sample-lan:honest",
        "sample-turn-sapling-3|eee|",
      ],
    },
  },
  "sample-proposition-umbrella": {
    people: ["sample-lan", "sample-minh", "sample-old-man", "reader"],
    steps: {
      base: [
        "sample-turn-umbrella-1|effe|",
        "sample-turn-umbrella-2|eABe|sample-minh:guess_right",
      ],
    },
  },
  "sample-proposition-football": {
    people: ["sample-lan", "sample-minh", "reader"],
    steps: {
      base: [
        "sample-turn-football-1|efe|",
        "sample-turn-football-2|eCe|sample-lan:lie",
        "sample-turn-football-3|DCe|sample-minh:mistaken",
      ],
      other: [
        "sample-turn-football-1|efe|",
        "sample-turn-football-2|eEe|sample-lan:honest",
        "sample-turn-football-3|eEe|sample-minh:honest",
      ],
    },
  },
  "sample-proposition-watering": {
    people: ["sample-old-man", "sample-lan", "reader"],
    steps: {
      base: [
        "sample-turn-watering-1|efe|",
        "sample-turn-watering-2|eFe|sample-old-man:honest",
        "sample-turn-watering-3|eFe|sample-lan:honest",
      ],
      other: [
        "sample-turn-watering-1|efe|",
        "sample-turn-watering-2|eGe|sample-old-man:lie",
        "sample-turn-watering-3|HGe|sample-lan:mistaken",
      ],
    },
  },
  "sample-proposition-knock": {
    people: ["sample-old-man", "sample-mother", "reader"],
    steps: {
      base: [
        "sample-turn-knock-1|efe|",
        "sample-turn-knock-2|eIe|sample-old-man:honest",
        "sample-turn-knock-3|eIe|sample-mother:honest",
      ],
    },
  },
};

// Kết quả `suggest_closing` và `closing_state` ở từng chỗ, từ điểm bắt đầu trở đi (P-E50). Mỗi dòng là
// «các chỗ|gợi ý|lượt không tính|người còn tin sai»; chỗ là nhãn cảnh, hoặc số Chương khi đóng ở cả Chương. Gợi ý khác
// nhau theo tùy chọn thì ghi bốn phần cách bằng «;» theo thứ tự ở `OPTION_ORDER`.
const CLOSINGS: Readonly<
  Record<string, Readonly<Record<string, readonly string[]>>>
> = {
  "sample-proposition-pot": {
    base: [
      "20.3|sample-old-man:unknown,sample-mother:unknown|sample-turn-pot-2,sample-turn-pot-3,sample-turn-pot-4,sample-turn-pot-5,sample-turn-pot-6,sample-turn-pot-7|",
      "20.4|sample-old-man:wrong,sample-mother:unknown|sample-turn-pot-3,sample-turn-pot-4,sample-turn-pot-5,sample-turn-pot-6,sample-turn-pot-7|sample-old-man",
      "20.5|sample-old-man:wrong,sample-mother:unknown|sample-turn-pot-4,sample-turn-pot-5,sample-turn-pot-6,sample-turn-pot-7|sample-old-man",
      "20.6,20.10,21.2,21.3,20,21|sample-old-man:wrong|sample-turn-pot-5,sample-turn-pot-6,sample-turn-pot-7|sample-old-man",
      "22.1|sample-old-man:wrong|sample-turn-pot-6,sample-turn-pot-7|sample-old-man",
      "22.2,22.3,22|partial||",
    ],
    dung: [
      "20.3|sample-old-man:unknown,sample-mother:unknown|sample-turn-pot-2,sample-turn-pot-3,sample-turn-pot-4,sample-turn-pot-5,sample-turn-pot-6,sample-turn-pot-7|",
      "20.4|sample-mother:unknown|sample-turn-pot-3,sample-turn-pot-4,sample-turn-pot-5,sample-turn-pot-6,sample-turn-pot-7|",
      "20.5|sample-mother:unknown|sample-turn-pot-4,sample-turn-pot-5,sample-turn-pot-6,sample-turn-pot-7|",
      "20.6,20.10,21.2,21.3,20,21|sample-mother:wrong|sample-turn-pot-5,sample-turn-pot-6,sample-turn-pot-7|sample-mother",
      "22.1|sample-mother:wrong|sample-turn-pot-6,sample-turn-pot-7|sample-mother",
      "22.2,22.3,22|sample-mother:wrong||sample-mother",
    ],
    extra: [
      "20.3|sample-old-man:unknown,sample-mother:unknown|sample-turn-pot-2,sample-turn-pot-3,sample-turn-pot-4,sample-turn-pot-5,sample-turn-pot-6,sample-turn-pot-7,extra|",
      "20.4|sample-old-man:wrong,sample-mother:unknown|sample-turn-pot-3,sample-turn-pot-4,sample-turn-pot-5,sample-turn-pot-6,sample-turn-pot-7,extra|sample-old-man",
      "20.5|sample-old-man:wrong,sample-mother:unknown|sample-turn-pot-4,sample-turn-pot-5,sample-turn-pot-6,sample-turn-pot-7,extra|sample-old-man",
      "20.6,20.10,21.2,21.3,20,21|sample-old-man:wrong|sample-turn-pot-5,sample-turn-pot-6,sample-turn-pot-7,extra|sample-old-man",
      "22.1|sample-old-man:wrong|sample-turn-pot-6,sample-turn-pot-7,extra|sample-old-man",
      "22.2|partial|extra|",
      "22.3,22|partial||",
    ],
    "extra+dung": [
      "20.3|sample-old-man:unknown,sample-mother:unknown|sample-turn-pot-2,sample-turn-pot-3,sample-turn-pot-4,sample-turn-pot-5,sample-turn-pot-6,sample-turn-pot-7,extra|",
      "20.4|sample-mother:unknown|sample-turn-pot-3,sample-turn-pot-4,sample-turn-pot-5,sample-turn-pot-6,sample-turn-pot-7,extra|",
      "20.5|sample-mother:unknown|sample-turn-pot-4,sample-turn-pot-5,sample-turn-pot-6,sample-turn-pot-7,extra|",
      "20.6,20.10,21.2,21.3,20,21|sample-mother:wrong|sample-turn-pot-5,sample-turn-pot-6,sample-turn-pot-7,extra|sample-mother",
      "22.1|sample-mother:wrong|sample-turn-pot-6,sample-turn-pot-7,extra|sample-mother",
      "22.2|sample-mother:wrong|extra|sample-mother",
      "22.3,22|sample-mother:wrong||sample-mother",
    ],
    no_evidence: [
      "20.3|sample-old-man:unknown,sample-mother:unknown|sample-turn-pot-2,sample-turn-pot-3,sample-turn-pot-4,sample-turn-pot-5,sample-turn-pot-6|",
      "20.4|sample-old-man:wrong,sample-mother:unknown|sample-turn-pot-3,sample-turn-pot-4,sample-turn-pot-5,sample-turn-pot-6|sample-old-man",
      "20.5|sample-old-man:wrong,sample-mother:unknown|sample-turn-pot-4,sample-turn-pot-5,sample-turn-pot-6|sample-old-man",
      "20.6,20.10,21.2,21.3,20,21|sample-old-man:wrong|sample-turn-pot-5,sample-turn-pot-6|sample-old-man",
      "22.1|sample-old-man:wrong|sample-turn-pot-6|sample-old-man",
      "22.2,22.3,22|sample-old-man:wrong||sample-old-man",
    ],
    "no_evidence+dung": [
      "20.3|sample-old-man:unknown,sample-mother:unknown|sample-turn-pot-2,sample-turn-pot-3,sample-turn-pot-4,sample-turn-pot-5,sample-turn-pot-6|",
      "20.4|sample-mother:unknown|sample-turn-pot-3,sample-turn-pot-4,sample-turn-pot-5,sample-turn-pot-6|",
      "20.5|sample-mother:unknown|sample-turn-pot-4,sample-turn-pot-5,sample-turn-pot-6|",
      "20.6,20.10,21.2,21.3,20,21|sample-mother:wrong|sample-turn-pot-5,sample-turn-pot-6|sample-mother",
      "22.1|sample-mother:wrong|sample-turn-pot-6|sample-mother",
      "22.2,22.3,22|sample-mother:wrong||sample-mother",
    ],
    "no_evidence+extra": [
      "20.3|sample-old-man:unknown,sample-mother:unknown|sample-turn-pot-2,sample-turn-pot-3,sample-turn-pot-4,sample-turn-pot-5,sample-turn-pot-6,extra|",
      "20.4|sample-old-man:wrong,sample-mother:unknown|sample-turn-pot-3,sample-turn-pot-4,sample-turn-pot-5,sample-turn-pot-6,extra|sample-old-man",
      "20.5|sample-old-man:wrong,sample-mother:unknown|sample-turn-pot-4,sample-turn-pot-5,sample-turn-pot-6,extra|sample-old-man",
      "20.6,20.10,21.2,21.3,20,21|sample-old-man:wrong|sample-turn-pot-5,sample-turn-pot-6,extra|sample-old-man",
      "22.1|sample-old-man:wrong|sample-turn-pot-6,extra|sample-old-man",
      "22.2|sample-old-man:wrong|extra|sample-old-man",
      "22.3,22|sample-old-man:wrong||sample-old-man",
    ],
    "no_evidence+extra+dung": [
      "20.3|sample-old-man:unknown,sample-mother:unknown|sample-turn-pot-2,sample-turn-pot-3,sample-turn-pot-4,sample-turn-pot-5,sample-turn-pot-6,extra|",
      "20.4|sample-mother:unknown|sample-turn-pot-3,sample-turn-pot-4,sample-turn-pot-5,sample-turn-pot-6,extra|",
      "20.5|sample-mother:unknown|sample-turn-pot-4,sample-turn-pot-5,sample-turn-pot-6,extra|",
      "20.6,20.10,21.2,21.3,20,21|sample-mother:wrong|sample-turn-pot-5,sample-turn-pot-6,extra|sample-mother",
      "22.1|sample-mother:wrong|sample-turn-pot-6,extra|sample-mother",
      "22.2|sample-mother:wrong|extra|sample-mother",
      "22.3,22|sample-mother:wrong||sample-mother",
    ],
    no_pretend: [
      "20.3|sample-old-man:unknown,sample-mother:unknown|sample-turn-pot-2,sample-turn-pot-3,sample-turn-pot-4,sample-turn-pot-5,sample-turn-pot-7|",
      "20.4|sample-old-man:wrong,sample-mother:unknown|sample-turn-pot-3,sample-turn-pot-4,sample-turn-pot-5,sample-turn-pot-7|sample-old-man",
      "20.5|sample-old-man:wrong,sample-mother:unknown|sample-turn-pot-4,sample-turn-pot-5,sample-turn-pot-7|sample-old-man",
      "20.6,20.10,21.2,21.3,20,21|sample-old-man:wrong|sample-turn-pot-5,sample-turn-pot-7|sample-old-man",
      "22.1|sample-old-man:wrong|sample-turn-pot-7|sample-old-man",
      "22.2,22.3,22|partial||",
    ],
    "no_pretend+dung": [
      "20.3|sample-old-man:unknown,sample-mother:unknown|sample-turn-pot-2,sample-turn-pot-3,sample-turn-pot-4,sample-turn-pot-5,sample-turn-pot-7|",
      "20.4|sample-mother:unknown|sample-turn-pot-3,sample-turn-pot-4,sample-turn-pot-5,sample-turn-pot-7|",
      "20.5|sample-mother:unknown|sample-turn-pot-4,sample-turn-pot-5,sample-turn-pot-7|",
      "20.6,20.10,21.2,21.3,20,21|sample-mother:wrong|sample-turn-pot-5,sample-turn-pot-7|sample-mother",
      "22.1|sample-mother:wrong|sample-turn-pot-7|sample-mother",
      "22.2,22.3,22|sample-mother:wrong||sample-mother",
    ],
    "no_pretend+extra": [
      "20.3|sample-old-man:unknown,sample-mother:unknown|sample-turn-pot-2,sample-turn-pot-3,sample-turn-pot-4,sample-turn-pot-5,sample-turn-pot-7,extra|",
      "20.4|sample-old-man:wrong,sample-mother:unknown|sample-turn-pot-3,sample-turn-pot-4,sample-turn-pot-5,sample-turn-pot-7,extra|sample-old-man",
      "20.5|sample-old-man:wrong,sample-mother:unknown|sample-turn-pot-4,sample-turn-pot-5,sample-turn-pot-7,extra|sample-old-man",
      "20.6,20.10,21.2,21.3,20,21|sample-old-man:wrong|sample-turn-pot-5,sample-turn-pot-7,extra|sample-old-man",
      "22.1|sample-old-man:wrong|sample-turn-pot-7,extra|sample-old-man",
      "22.2|partial|extra|",
      "22.3,22|partial||",
    ],
    "no_pretend+extra+dung": [
      "20.3|sample-old-man:unknown,sample-mother:unknown|sample-turn-pot-2,sample-turn-pot-3,sample-turn-pot-4,sample-turn-pot-5,sample-turn-pot-7,extra|",
      "20.4|sample-mother:unknown|sample-turn-pot-3,sample-turn-pot-4,sample-turn-pot-5,sample-turn-pot-7,extra|",
      "20.5|sample-mother:unknown|sample-turn-pot-4,sample-turn-pot-5,sample-turn-pot-7,extra|",
      "20.6,20.10,21.2,21.3,20,21|sample-mother:wrong|sample-turn-pot-5,sample-turn-pot-7,extra|sample-mother",
      "22.1|sample-mother:wrong|sample-turn-pot-7,extra|sample-mother",
      "22.2|sample-mother:wrong|extra|sample-mother",
      "22.3,22|sample-mother:wrong||sample-mother",
    ],
    "no_pretend+no_evidence": [
      "20.3|sample-old-man:unknown,sample-mother:unknown|sample-turn-pot-2,sample-turn-pot-3,sample-turn-pot-4,sample-turn-pot-5|",
      "20.4|sample-old-man:wrong,sample-mother:unknown|sample-turn-pot-3,sample-turn-pot-4,sample-turn-pot-5|sample-old-man",
      "20.5|sample-old-man:wrong,sample-mother:unknown|sample-turn-pot-4,sample-turn-pot-5|sample-old-man",
      "20.6,20.10,21.2,21.3,20,21|sample-old-man:wrong|sample-turn-pot-5|sample-old-man",
      "22.1,22.2,22.3,22|sample-old-man:wrong||sample-old-man",
    ],
    "no_pretend+no_evidence+dung": [
      "20.3|sample-old-man:unknown,sample-mother:unknown|sample-turn-pot-2,sample-turn-pot-3,sample-turn-pot-4,sample-turn-pot-5|",
      "20.4|sample-mother:unknown|sample-turn-pot-3,sample-turn-pot-4,sample-turn-pot-5|",
      "20.5|sample-mother:unknown|sample-turn-pot-4,sample-turn-pot-5|",
      "20.6,20.10,21.2,21.3,20,21|sample-mother:wrong|sample-turn-pot-5|sample-mother",
      "22.1,22.2,22.3,22|sample-mother:wrong||sample-mother",
    ],
    "no_pretend+no_evidence+extra": [
      "20.3|sample-old-man:unknown,sample-mother:unknown|sample-turn-pot-2,sample-turn-pot-3,sample-turn-pot-4,sample-turn-pot-5,extra|",
      "20.4|sample-old-man:wrong,sample-mother:unknown|sample-turn-pot-3,sample-turn-pot-4,sample-turn-pot-5,extra|sample-old-man",
      "20.5|sample-old-man:wrong,sample-mother:unknown|sample-turn-pot-4,sample-turn-pot-5,extra|sample-old-man",
      "20.6,20.10,21.2,21.3,20,21|sample-old-man:wrong|sample-turn-pot-5,extra|sample-old-man",
      "22.1,22.2|sample-old-man:wrong|extra|sample-old-man",
      "22.3,22|sample-old-man:wrong||sample-old-man",
    ],
    "no_pretend+no_evidence+extra+dung": [
      "20.3|sample-old-man:unknown,sample-mother:unknown|sample-turn-pot-2,sample-turn-pot-3,sample-turn-pot-4,sample-turn-pot-5,extra|",
      "20.4|sample-mother:unknown|sample-turn-pot-3,sample-turn-pot-4,sample-turn-pot-5,extra|",
      "20.5|sample-mother:unknown|sample-turn-pot-4,sample-turn-pot-5,extra|",
      "20.6,20.10,21.2,21.3,20,21|sample-mother:wrong|sample-turn-pot-5,extra|sample-mother",
      "22.1,22.2|sample-mother:wrong|extra|sample-mother",
      "22.3,22|sample-mother:wrong||sample-mother",
    ],
  },
  "sample-proposition-bike": {
    base: [
      "20.5,20.6,20.10,20|sample-lan:unknown,reader:unknown;sample-lan:unknown,reader:unknown;sample-lan:unknown;sample-lan:unknown|sample-turn-bike-2,sample-turn-bike-3,sample-turn-bike-4|",
      "21.2,21.3,21|reader:unknown;reader:unknown;resolved;resolved|sample-turn-bike-3,sample-turn-bike-4|",
      "22.1,22.2|resolved|sample-turn-bike-4|",
      "22.3,22|resolved||",
    ],
  },
  "sample-proposition-sapling": {
    base: [
      "20.5,20.6,20.10,21.2,21.3,20,21|sample-old-man:unknown|sample-turn-sapling-2,sample-turn-sapling-3|",
      "22.1|partial|sample-turn-sapling-3|",
      "22.2,22.3,22|resolved||",
    ],
  },
  "sample-proposition-umbrella": {
    base: [
      "21.2,21.3,21|sample-minh:unknown,sample-old-man:unknown|sample-turn-umbrella-2|",
      "22.1,22.2,22.3,22|resolved;sample-old-man:unknown;resolved;sample-old-man:unknown||",
    ],
  },
  "sample-proposition-football": {
    base: [
      "20.5,20.6,20.10,20|sample-minh:unknown|sample-turn-football-2,sample-turn-football-3|",
      "21.2,21.3,22.1,21|sample-minh:wrong|sample-turn-football-3|sample-minh",
      "22.2,22.3,22|sample-lan:wrong,sample-minh:wrong||sample-lan,sample-minh",
    ],
    other: [
      "20.5,20.6,20.10,20|sample-minh:unknown|sample-turn-football-2,sample-turn-football-3|",
      "21.2,21.3,22.1,21|resolved|sample-turn-football-3|",
      "22.2,22.3,22|resolved||",
    ],
  },
  "sample-proposition-watering": {
    base: [
      "20.5,20.6,20.10,20|sample-lan:unknown|sample-turn-watering-2,sample-turn-watering-3|",
      "21.2,21.3,22.1,21|resolved|sample-turn-watering-3|",
      "22.2,22.3,22|resolved||",
    ],
    other: [
      "20.5,20.6,20.10,20|sample-lan:unknown|sample-turn-watering-2,sample-turn-watering-3|",
      "21.2,21.3,22.1,21|sample-lan:wrong|sample-turn-watering-3|sample-lan",
      "22.2,22.3,22|sample-old-man:wrong,sample-lan:wrong||sample-old-man,sample-lan",
    ],
  },
  "sample-proposition-knock": {
    base: [
      "20.5,20.6,20.10,20|sample-mother:unknown|sample-turn-knock-2,sample-turn-knock-3|",
      "21.2,21.3,22.1,21|resolved|sample-turn-knock-3|",
      "22.2,22.3,22|resolved||",
    ],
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

// Thứ tự bốn phần của một gợi ý khác nhau theo tùy chọn: [tính Độc giả, tính người đúng nhờ căn cứ sai].
const OPTION_ORDER = ["true,true", "true,false", "false,true", "false,false"];

function suggestion(text: string): ClosingSuggestion {
  if (text === "unavailable") return text;
  if (text === "resolved" || text === "partial") return { close: text };
  return {
    open: text.split(",").map((item) => {
      const [subject, grade] = item.split(":");
      return { subject, grade: grade as Lacking["grade"] };
    }),
  };
}

const ids = (text: string) => (text ? text.split(",") : []);

export function storedClosing(
  propositionId: string,
  variant: string,
  place: ClosingPlace,
  options: ClosingOptions,
  extraTurnId?: string,
):
  | (Pick<ClosingState, "ignored_turns" | "still_wrong"> & {
      readonly suggestion: ClosingSuggestion;
    })
  | undefined {
  const key =
    place.scene_id?.replace("sample-scene-", "") ?? String(place.chapter_no);
  const row = CLOSINGS[propositionId]?.[variant]
    ?.map((line) => line.split("|"))
    .find(([places]) => places.split(",").includes(key));
  if (!row) return undefined;
  const [, suggestions, ignored, wrong] = row;
  const parts = suggestions.split(";");
  const at = OPTION_ORDER.indexOf(
    `${options.count_reader},${options.count_lucky}`,
  );
  return {
    suggestion: suggestion(parts[at] ?? parts[0]),
    ignored_turns: ids(ignored).map((id) =>
      id === EXTRA_TURN && extraTurnId ? extraTurnId : id,
    ),
    still_wrong: ids(wrong),
  };
}
