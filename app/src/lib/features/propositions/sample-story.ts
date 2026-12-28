// Người, cảnh và mệnh đề của ví dụ chậu cây (phiếu P-E21, A8 dòng 1618). Bộ mẫu chung chưa có Lan, Dũng, ông lão và
// Chương 20–22 nên ghi ở đây. `sample-tables.ts` sinh từ chính các lượt này bằng lõi: đổi lượt thì phải sinh lại.
import type { SAMPLE_WORKSPACE } from "../../samples/workspace";
import type {
  Person,
  Proposition,
  Reaction,
  Recipient,
  Scene,
  SpokenAnswer,
  Turn,
  TurnFields,
  TurnKind,
} from "./propositions";

const DUNG = "sample-dung";
const LAN = "sample-lan";
const MINH = "sample-minh";
const WORKER = "sample-worker";
const OLD_MAN = "sample-old-man";
const MOTHER = "sample-mother";
const DOC = "reader";

export const PEOPLE: readonly Person[] = [
  { id: DUNG, name: "Dũng", note: "nhân vật chính" },
  { id: LAN, name: "Lan", note: "nhân vật chính" },
  { id: MINH, name: "Minh", note: "bạn Dũng" },
  { id: WORKER, name: "Anh thợ", note: "thợ công trình" },
  { id: OLD_MAN, name: "Ông lão", note: "hàng xóm, chủ chậu cây" },
  { id: MOTHER, name: "Mẹ Dũng", note: "không có mặt lúc chậu vỡ" },
];

export const THINGS: readonly Person[] = [
  { id: "sample-pot", name: "Chậu cây", note: "đồ vật" },
  { id: "sample-fence", name: "Hàng rào công trình", note: "đồ vật" },
];

const scene = (
  label: string,
  title: string,
  present: readonly string[],
): Scene => ({
  scene_id: `sample-scene-${label}`,
  chapter_no: Number(label.split(".")[0]),
  label,
  title,
  present,
});

export const SCENES: readonly Scene[] = [
  scene("20.2", "Đá bóng", [DUNG, LAN, MINH]),
  scene("20.3", "Thợ làm rơi đồ, chậu vỡ", [DUNG, LAN, MINH, WORKER]),
  scene("20.4", "Ông lão về", [DUNG, LAN, WORKER, OLD_MAN]),
  scene("20.5", "Dũng bị đổ lỗi", [DUNG, LAN, MINH, OLD_MAN]),
  scene("20.6", "Về nhà", [DUNG, MOTHER]),
  scene("20.10", "Đêm gió lớn", [MINH]),
  scene("21.2", "Minh để ý", [DUNG, MINH, LAN]),
  scene("21.3", "Lời đồn đầu hẻm", [WORKER, OLD_MAN, MOTHER]),
  scene("22.1", "Minh nhận bừa", [MINH, OLD_MAN, LAN]),
  scene("22.2", "Ông lão “bỏ qua”", [OLD_MAN, MINH, LAN]),
  scene("22.3", "Lan sang nhà Dũng", [LAN, MOTHER]),
];

const at = (label: string) => `sample-scene-${label}`;
const is = (answer_id: string): SpokenAnswer => ({ answer_id, negated: false });
const isNot = (answer_id: string): SpokenAnswer => ({
  answer_id,
  negated: true,
});
const seen = (...people: string[]): Recipient[] =>
  people.map((subject) => ({ subject, reaction: null }));
const heard = (reaction: Reaction, ...people: string[]): Recipient[] =>
  people.map((subject) => ({ subject, reaction }));

function turn(
  turn_id: string,
  label: string,
  kind: TurnKind,
  from: readonly string[],
  to: readonly Recipient[],
  answer: SpokenAnswer | null,
  quote: string | null = null,
  implication: TurnFields["implication"] = null,
): Turn {
  return {
    turn_id: `sample-turn-${turn_id}`,
    scene_id: at(label),
    kind,
    from,
    to,
    answer,
    implication,
    hidden: false,
    quote,
  };
}

function answers(
  rows: Readonly<Record<string, string>>,
  final?: string,
): Proposition["answers"] {
  return Object.entries(rows).map(([answer_id, text]) => ({
    answer_id,
    text,
    is_final: answer_id === final,
  }));
}

const FIRST_CREATED = 1_796_342_400_000;
const HOUR = 3_600_000;

type Seed = Pick<
  Proposition,
  "question" | "participants" | "subjects" | "answers" | "turns"
> & { readonly start: string; readonly conflict?: string };

const seed = (
  id: string,
  index: number,
  { start, conflict, ...fields }: Seed,
): Proposition => ({
  ...fields,
  proposition_id: `sample-proposition-${id}`,
  status: "open",
  created_utc_ms: FIRST_CREATED + index * HOUR,
  start_scene_id: at(start),
  note: null,
  conflict_turn_id: conflict ? `sample-turn-${conflict}` : null,
});

export const POT = "sample-proposition-pot";
export const POT_WORKER = "pot-worker";
export const POT_DUNG = "pot-dung";
// Hai lượt cuối cùng cảnh 22.2: chỉ hai lượt này tắt được ở bản mẫu.
export const POT_PRETEND = "sample-turn-pot-6";
export const POT_EVIDENCE = "sample-turn-pot-7";

// Lượt thêm duy nhất đã có bảng tính sẵn; hộp thêm lượt điền sẵn đúng nội dung này.
export const POT_EXTRA: TurnFields = {
  scene_id: at("22.3"),
  kind: "say",
  from: [LAN],
  to: heard("doubt", MOTHER),
  answer: is(POT_WORKER),
  implication: null,
};

export const PROPOSITIONS: readonly Proposition[] = [
  seed("pot", 6, {
    question: "Ai làm vỡ chậu cây?",
    start: "20.3",
    participants: [DUNG, LAN, MINH, WORKER, OLD_MAN, MOTHER],
    subjects: ["sample-pot"],
    answers: answers(
      { [POT_WORKER]: "Anh thợ", [POT_DUNG]: "Dũng", "pot-minh": "Minh" },
      POT_WORKER,
    ),
    conflict: "pot-2",
    turns: [
      turn(
        "pot-1",
        "20.3",
        "witness",
        [],
        seen(DUNG, LAN, MINH, WORKER, DOC),
        null,
        "Anh thợ làm rơi cây sắt",
      ),
      turn(
        "pot-2",
        "20.4",
        "say",
        [WORKER],
        heard("believe", OLD_MAN),
        is(POT_DUNG),
        "“Thằng nhỏ đá bóng làm bể đó bác”",
      ),
      turn(
        "pot-3",
        "20.5",
        "rebut",
        [LAN, MINH],
        heard("disbelieve", OLD_MAN),
        isNot(POT_DUNG),
        "Lan, Minh cãi lại",
      ),
      turn(
        "pot-4",
        "20.6",
        "say",
        [DUNG],
        heard("believe", MOTHER),
        isNot(POT_DUNG),
        "“Không phải con làm”",
      ),
      turn(
        "pot-5",
        "22.1",
        "say",
        [MINH],
        heard("disbelieve", OLD_MAN),
        is("pot-minh"),
        "“Con làm vỡ đó ông”",
      ),
      turn(
        "pot-6",
        "22.2",
        "pretend",
        [OLD_MAN],
        seen(MINH, LAN),
        is("pot-minh"),
        "“Thôi, ông bỏ qua”, độc thoại vẫn nghi Dũng",
      ),
      turn(
        "pot-7",
        "22.2",
        "evidence",
        [],
        seen(OLD_MAN),
        null,
        "Đoạn camera nhà bên",
      ),
    ],
  }),
  seed("fence", 5, {
    question: "Ai làm đổ hàng rào công trình?",
    start: "20.10",
    participants: [MINH, WORKER, OLD_MAN, MOTHER, DUNG],
    subjects: ["sample-fence"],
    answers: answers(
      { "fence-wind": "Gió lớn", "fence-kids": "Đám trẻ hẻm trên" },
      "fence-wind",
    ),
    turns: [
      turn(
        "fence-1",
        "20.10",
        "witness",
        [],
        seen(MINH),
        null,
        "Minh thấy gió giật đổ hàng rào",
      ),
      turn(
        "fence-2",
        "21.3",
        "propaganda",
        [WORKER],
        [...seen(OLD_MAN, MOTHER), ...heard("doubt", DOC)],
        is("fence-kids"),
        "“Tụi nhỏ hẻm trên phá chớ ai”",
      ),
      turn(
        "fence-3",
        "22.1",
        "say",
        [WORKER],
        heard("believe", DUNG),
        is("fence-wind"),
        "“Chắc tại gió thôi”, anh thợ nói cho qua chuyện",
      ),
      turn(
        "fence-4",
        "22.2",
        "say",
        [OLD_MAN],
        heard("doubt", LAN),
        is("fence-kids"),
        "“Tụi hẻm trên đó con”",
      ),
    ],
  }),
  seed("ball", 4, {
    question: "Dũng có đá bóng trước hiên lúc chậu vỡ?",
    start: "20.3",
    participants: [DUNG, LAN, MINH, WORKER, MOTHER],
    subjects: ["sample-pot"],
    answers: answers({ "ball-yes": "Có", "ball-no": "Không" }, "ball-yes"),
    turns: [
      turn(
        "ball-1",
        "20.3",
        "witness",
        [],
        seen(DUNG, LAN, MINH, WORKER, DOC),
        null,
        "Dũng vừa sút bóng về phía hiên",
      ),
    ],
  }),
  seed("pay", 3, {
    question: "Ai phải đền chậu?",
    start: "20.5",
    participants: [OLD_MAN, DUNG, LAN, MINH, MOTHER],
    subjects: ["sample-pot"],
    answers: answers({ "pay-dung": "Nhà Dũng", "pay-worker": "Anh thợ" }),
    turns: [
      turn(
        "pay-1",
        "20.5",
        "say",
        [OLD_MAN],
        heard("disbelieve", DUNG, LAN, MINH),
        is("pay-dung"),
        "“Mai đền chậu cho tao!”",
      ),
      turn(
        "pay-2",
        "20.6",
        "say",
        [DUNG],
        heard("believe", MOTHER),
        isNot("pay-dung"),
        "“Nhà mình khỏi đền, con ngồi coi thôi mà”",
        { proposition_id: "sample-proposition-ball", answer_id: "ball-no" },
      ),
    ],
  }),
  seed("crush", 2, {
    question: "Dũng có thích Lan không?",
    start: "20.2",
    participants: [DUNG, MINH],
    subjects: [],
    answers: answers({ "crush-yes": "Có", "crush-no": "Không" }, "crush-yes"),
    turns: [
      turn(
        "crush-1",
        "20.2",
        "reveal",
        [DUNG],
        heard("doubt", DOC),
        is("crush-yes"),
        "Dũng chuyền bóng cho Lan rồi đứng nhìn theo",
      ),
      turn(
        "crush-2",
        "21.2",
        "reveal",
        [DUNG],
        heard("doubt", MINH),
        is("crush-yes"),
        "Minh thấy Dũng đỏ mặt khi Lan tới",
      ),
    ],
  }),
  seed("secret", 1, {
    question: "Vì sao ông lão quý chậu cây đến vậy?",
    start: "20.4",
    participants: [OLD_MAN, DUNG],
    subjects: ["sample-pot"],
    answers: answers({ "secret-wife": "Của bà lão để lại" }),
    turns: [],
  }),
];

type Workspace = Pick<
  typeof SAMPLE_WORKSPACE,
  | "chapters"
  | "wiki_profiles"
  | "tl_scenes"
  | "prop_propositions"
  | "prop_answers"
  | "prop_participants"
  | "prop_turns"
  | "prop_turn_people"
>;

// Hai mệnh đề, sáu cảnh và hai người đã có trong bộ mẫu chung, đổi sang hình của màn.
export function workspaceStory(workspace: Workspace) {
  const chapter = workspace.chapters.find(({ chapter_no }) => chapter_no === 1);
  const used = new Set(
    workspace.prop_participants.map(({ subject_id }) => subject_id),
  );
  const profile = ({
    profile_id,
    title,
    summary,
  }: Workspace["wiki_profiles"][number]): Person => ({
    id: profile_id,
    name: title,
    note: summary,
  });
  const people = workspace.wiki_profiles
    .filter(({ profile_id }) => used.has(profile_id))
    .map(profile);
  const scenes: readonly Scene[] = workspace.tl_scenes
    .filter(({ volume_id }) => volume_id !== null)
    .map(({ scene_id, title }, index) => ({
      scene_id,
      chapter_no: chapter?.chapter_no ?? 1,
      label: `${chapter?.chapter_no ?? 1}.${index + 1}`,
      title,
      present: people.map(({ id }) => id),
    }));
  const propositions = workspace.prop_propositions.map(
    ({
      proposition_id,
      question,
      status,
      created_utc_ms,
      start_scene_id,
    }): Proposition => ({
      proposition_id,
      question,
      status: status === "closed" ? "closed" : "open",
      created_utc_ms,
      start_scene_id,
      participants: [
        ...new Set(
          workspace.prop_participants
            .filter((row) => row.proposition_id === proposition_id)
            .map(({ subject_id }) => subject_id),
        ),
      ],
      subjects: [],
      note: null,
      answers: workspace.prop_answers
        .filter((row) => row.proposition_id === proposition_id)
        .map(({ answer_id, answer_text, is_final }) => ({
          answer_id,
          text: answer_text,
          is_final: is_final === 1,
        })),
      turns: workspace.prop_turns
        .filter((row) => row.proposition_id === proposition_id)
        .map((row): Turn => {
          const crowd = workspace.prop_turn_people.filter(
            ({ turn_id }) => turn_id === row.turn_id,
          );
          const subject = ({ subject_id }: (typeof crowd)[number]) =>
            subject_id ?? DOC;
          return {
            turn_id: row.turn_id,
            scene_id: row.scene_id,
            kind: row.turn_kind as TurnKind,
            from: crowd
              .filter(({ role_code }) => role_code === "from")
              .map(subject),
            to: crowd
              .filter(({ role_code }) => role_code === "to")
              .map((person) => ({
                subject: subject(person),
                reaction: person.reaction_code as Reaction | null,
              })),
            answer: row.leans_answer_id
              ? {
                  answer_id: row.leans_answer_id,
                  negated: row.answer_negated === 1,
                }
              : null,
            implication: null,
            hidden: false,
            quote: null,
          };
        }),
      conflict_turn_id: null,
    }),
  );
  return { people, scenes, propositions };
}
