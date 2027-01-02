// Kiểu và phép xếp của màn Mệnh đề (phiếu P-E21). Lõi chưa sinh kiểu cho mệnh đề, nên bảng câu trả lời chép đúng
// hình `AnswerTable` của `m06_prop/answers.rs`; phiếu nối lệnh P-E42 thay bằng kiểu sinh. Không có luật suy đáp án
// ở đây: mọi nhãn đọc từ bảng.
import type { ViewState } from "../../shell/view-state";

// Độc giả không có hồ sơ; người khác mang ID hồ sơ.
export const READER = "reader";

export type TurnKind =
  | "witness"
  | "say"
  | "rebut"
  | "reveal"
  | "pretend"
  | "evidence"
  | "propaganda"
  | "unmask";
export type Reaction = "believe" | "doubt" | "disbelieve";

// Ba loại hay dùng đứng sẵn ở hộp; năm loại còn lại mở bằng «Loại khác».
export const COMMON_KINDS = ["witness", "say", "pretend"] as const;
export const OTHER_KINDS = [
  "rebut",
  "reveal",
  "evidence",
  "propaganda",
  "unmask",
] as const satisfies readonly TurnKind[];

// Chép bảng trường của `m06_prop/turn_types.rs`: loại nào cũng có người nhận.
export interface KindFields {
  readonly from: boolean;
  readonly reaction: "required" | "optional" | null;
  readonly answer: boolean;
  readonly implication: boolean;
}

const KIND_FIELDS: Readonly<Record<TurnKind, KindFields>> = {
  say: { from: true, reaction: "required", answer: true, implication: true },
  rebut: { from: true, reaction: "required", answer: true, implication: true },
  reveal: {
    from: true,
    reaction: "required",
    answer: true,
    implication: false,
  },
  propaganda: {
    from: true,
    reaction: "optional",
    answer: true,
    implication: true,
  },
  pretend: { from: true, reaction: null, answer: true, implication: false },
  unmask: { from: false, reaction: null, answer: true, implication: true },
  evidence: { from: false, reaction: null, answer: false, implication: true },
  witness: { from: false, reaction: null, answer: false, implication: false },
};

export const kindFields = (kind: TurnKind): KindFields => KIND_FIELDS[kind];

export interface SpokenAnswer {
  readonly answer_id: string;
  readonly negated: boolean;
}

export type Held = "unknown" | "truth" | SpokenAnswer;
export type Verdict =
  | "unaware"
  | "unknown"
  | { readonly doubt: boolean | null }
  | "undetermined"
  | "right_for_wrong_reason"
  | "partial"
  | "known"
  | "hard_wrong"
  | "wrong";

export interface Cell {
  readonly verdict: Verdict;
  readonly held: Held;
  readonly level: "know" | "believe" | "doubt" | "hard" | null;
  readonly basis: "witness" | "heard" | "heard_lie" | "self_reported" | null;
  readonly shown: Held;
}

export type StatementKind =
  | "guess_right"
  | "guess_wrong"
  | "unfounded"
  | "honest"
  | "mistaken"
  | "lucky_lie"
  | "lie"
  | "unclassified";

export interface Statement {
  readonly speaker: string;
  readonly kind: StatementKind;
  readonly implied: "deceptive" | "unintentional" | null;
}

export interface Step {
  // Trống ở bước cuối gom ngụ ý từ mệnh đề khác.
  readonly turn_id: string | null;
  readonly statements: readonly Statement[];
  readonly cells: readonly Cell[];
}

export interface AnswerTable {
  readonly people: readonly string[];
  readonly steps: readonly Step[];
}

export interface Person {
  readonly id: string;
  readonly name: string;
  readonly note: string;
}

// Một chỗ kể: cảnh, hoặc cả Chương khi Chương chưa chia cảnh hay Timeline tắt (`live.ts` đặt ID riêng cho chỗ đó).
export interface Scene {
  readonly scene_id: string;
  // Số Chương của bản mẫu; trên kho thật là thứ tự kể, vì Chương có thể không có số.
  readonly chapter_no: number;
  // Tên Chương để hiện khi `chapter_no` chỉ là thứ tự.
  readonly chapter_label?: string;
  readonly label: string;
  readonly title: string;
  // Người có mặt, không kể Độc giả.
  readonly present: readonly string[];
  // Cả Chương, trong khi Chương đã chia cảnh.
  readonly whole?: boolean;
  // Cảnh hồi tưởng, hoặc Chương có cảnh hồi tưởng: bảng vẫn đọc theo thứ tự Chương (hàng 14 của P-F34).
  readonly flashback?: boolean;
}

export interface Answer {
  readonly answer_id: string;
  readonly text: string;
  readonly is_final: boolean;
  // Hồ sơ mà đáp án lấy tên lúc thêm; tên hồ sơ đổi thì chữ của đáp án không tự đổi.
  readonly profile_id?: string | null;
}

export interface Recipient {
  readonly subject: string;
  readonly reaction: Reaction | null;
}

export interface Implication {
  readonly proposition_id: string;
  readonly answer_id: string;
}

export interface TurnFields {
  readonly scene_id: string;
  readonly kind: TurnKind;
  readonly from: readonly string[];
  readonly to: readonly Recipient[];
  readonly answer: SpokenAnswer | null;
  readonly implication: Implication | null;
  // Câu đã nói hoặc chi tiết, không bắt buộc.
  readonly quote?: string | null;
}

export interface Turn extends TurnFields {
  readonly turn_id: string;
  readonly hidden: boolean;
  readonly quote: string | null;
  // Chỗ lõi đang lưu, khác `scene_id` khi Timeline tắt: chỉ các việc cùng chỗ này đổi thứ tự cho nhau được.
  readonly stored_scene?: string;
}

// Điều hộp Thêm việc gửi đi. `known`: việc của người đã biết từ trước, ghi ở chỗ sớm hơn (hàng 12 của P-F34).
export interface TurnEntry {
  readonly fields: TurnFields;
  readonly known?: TurnFields;
}

// Điểm kết thúc, chép hình `m06_prop/closings.rs` (P-E50).
export type ClosingKind = "resolved" | "partial" | "left_open" | "irrelevant";
export const CLOSING_KINDS: readonly ClosingKind[] = [
  "resolved",
  "partial",
  "left_open",
  "irrelevant",
];

// Bỏ trống cảnh là đóng ở cả Chương.
export interface ClosingPlace {
  readonly chapter_no: number;
  readonly scene_id: string | null;
}

export interface ClosingOptions {
  readonly count_reader: boolean;
  // Tính người đúng nhờ căn cứ sai là đã biết.
  readonly count_lucky: boolean;
}

// Lõi chỉ nêu người còn sai hoặc chưa biết.
export interface Lacking {
  readonly subject: string;
  readonly grade: "wrong" | "unknown";
}

export type ClosingSuggestion =
  | "unavailable"
  | { readonly open: readonly Lacking[] }
  | { readonly close: ClosingKind };

export interface Closing {
  readonly place: ClosingPlace;
  readonly kind: ClosingKind;
  // ID các đáp án cuối lúc đóng.
  readonly final_answers: readonly string[];
  readonly closed_utc_ms: number;
}

// `unplaced`: đóng kiểu cũ, không có chỗ đóng, mọi lượt vẫn tính.
export type ClosingRecord = "unplaced" | Closing;
export type ReopenReason = "final_changed" | "place_lost";

export interface ClosingState {
  readonly record: ClosingRecord;
  // Lượt sau chỗ đóng, không kể lượt đang tắt.
  readonly ignored_turns: readonly string[];
  readonly still_wrong: readonly string[];
  readonly reopen: readonly ReopenReason[];
}

export interface PropositionFields {
  readonly question: string;
  readonly answers: readonly {
    readonly text: string;
    readonly is_final: boolean;
    readonly profile_id?: string;
  }[];
  readonly start_scene_id: string;
  readonly participants: readonly string[];
  readonly subjects: readonly string[];
  readonly note: string | null;
}

export interface Proposition {
  readonly proposition_id: string;
  readonly question: string;
  readonly status: "open" | "closed";
  readonly created_utc_ms: number;
  readonly start_scene_id: string;
  // Timeline tắt mà câu hỏi đang bắt đầu ở một cảnh: không trả lại được chỗ đó nên chưa dời được.
  readonly start_held?: boolean;
  readonly participants: readonly string[];
  readonly subjects: readonly string[];
  readonly note: string | null;
  readonly answers: readonly Answer[];
  // Theo thứ tự kể.
  readonly turns: readonly Turn[];
  // Lượt có đáp án xung đột do nơi đọc báo, màn không tự suy ra.
  readonly conflict_turn_id: string | null;
  // Trống khi đang mở.
  readonly record: ClosingRecord | null;
}

// Lượt mất chỗ đứng: không có cột, hiện ở dải riêng. `code` chép `orphan_code` của lõi.
export interface LostTurn extends Turn {
  readonly code: string;
  // Tác giả đã ẩn khỏi dải.
  readonly put_away: boolean;
}

// Phần danh sách cần của một mệnh đề. Trên kho thật đọc từ `prop_list`, không cần lượt và bảng.
export interface Summary {
  readonly turn_count: number;
  // Chỗ kể có lượt, theo thứ tự kể.
  readonly places: readonly string[];
  readonly latest: string | null;
  // Các Chương có lượt, khi nguồn chỉ cho biết tới Chương: thay `places` ở câu tóm tắt và khoảng Chương.
  readonly chapters?: readonly {
    readonly no: number;
    readonly label: string;
  }[];
  // Mọi người có trong mệnh đề, và riêng người nói.
  readonly people: ReadonlySet<string>;
  readonly speakers: ReadonlySet<string>;
  // Nhãn từng người ở chỗ đang tính tới.
  readonly verdicts: ReadonlyMap<string, Verdict>;
}

export interface PropositionView extends Proposition {
  // Thiếu thì tính từ lượt và bảng (bản mẫu).
  readonly summary?: Summary;
  readonly table: AnswerTable;
  // Lượt bật tắt được, đáp án cuối chọn được, lượt xóa được.
  readonly switchable: readonly string[];
  readonly final_choices: readonly string[];
  readonly removable: readonly string[];
  // Nội dung điền sẵn của hộp thêm lượt.
  readonly draft: TurnFields | null;
  readonly closing: ClosingState | null;
  // Đóng và mở lại được.
  readonly closable: boolean;
  // Lý do cần mở lại khi chưa đọc `closing` (hàng của danh sách trên kho thật).
  readonly reopen?: readonly ReopenReason[];
  readonly lost?: readonly LostTurn[];
  // Các lượt lõi còn giữ cảnh mà Timeline đang tắt: dời sang Chương khác thì mất chỗ gắn.
  readonly held_scenes?: ReadonlyMap<string, string>;
}

// «Cần mở lại» vẫn là đã đóng ở lõi, nhưng phải thấy được ở danh sách, câu lọc và đầu trang (HD-196).
export type ShownStatus = "open" | "closed" | "reopen";

export function statusOf({
  status,
  closing,
  reopen,
}: PropositionView): ShownStatus {
  return status === "closed" && (closing?.reopen ?? reopen ?? []).length > 0
    ? "reopen"
    : status;
}

export interface Board {
  readonly people: readonly Person[];
  // Theo thứ tự kể.
  readonly scenes: readonly Scene[];
  // Hồ sơ gắn được, gồm cả nơi chốn và đồ vật.
  readonly profiles: readonly Person[];
  readonly propositions: readonly PropositionView[];
  // Hồ sơ Dùng chung: lõi chưa nhận ở mệnh đề, phải sao chép sang Truyện trước.
  readonly shared?: readonly Person[];
  // Riêng các nhân vật trong số đó, cho ô chọn người.
  readonly shared_people?: readonly Person[];
  // Mệnh đề mà lõi trả cho vai «biết đúng» hay «tin sai» của người đang lọc. Vắng: bản mẫu tự xét.
  readonly standing?: ReadonlySet<string>;
}

export function canWrite(situation: ViewState): boolean {
  return !["loading", "read_only", "busy", "locked", "off"].includes(situation);
}

export type VerdictCode =
  | Exclude<Verdict, { readonly doubt: boolean | null }>
  | "doubt_right"
  | "doubt_wrong"
  | "doubt_open";

export function verdictCode(verdict: Verdict): VerdictCode {
  if (typeof verdict === "string") return verdict;
  if (verdict.doubt === null) return "doubt_open";
  return verdict.doubt ? "doubt_right" : "doubt_wrong";
}

export function sameHeld(left: Held, right: Held): boolean {
  if (typeof left === "string" || typeof right === "string") {
    return left === right;
  }
  return left.answer_id === right.answer_id && left.negated === right.negated;
}

function sameCell(left: Cell, right: Cell): boolean {
  return (
    verdictCode(left.verdict) === verdictCode(right.verdict) &&
    left.level === right.level &&
    left.basis === right.basis &&
    sameHeld(left.held, right.held) &&
    sameHeld(left.shown, right.shown)
  );
}

// Một cột của bảng: lượt có kết quả, lượt đang tắt, lượt sau điểm kết thúc, lượt chưa có kết quả, hoặc bước ngụ ý.
export interface Column {
  readonly key: string;
  readonly turn: Turn | null;
  readonly scene: Scene | null;
  readonly step: Step | null;
  readonly state: "ready" | "off" | "after" | "pending";
}

export const IMPLIED_COLUMN = "implied";

export function columnsOf(
  { turns, table, closing }: PropositionView,
  scenes: readonly Scene[],
): readonly Column[] {
  const sceneOf = new Map(scenes.map((scene) => [scene.scene_id, scene]));
  const stepOf = new Map(table.steps.map((step) => [step.turn_id, step]));
  const ignored = new Set(closing?.ignored_turns);
  const columns: Column[] = turns.map((turn) => {
    const after = ignored.has(turn.turn_id);
    const step =
      turn.hidden || after ? null : (stepOf.get(turn.turn_id) ?? null);
    return {
      key: turn.turn_id,
      turn,
      scene: sceneOf.get(turn.scene_id) ?? null,
      step,
      state: turn.hidden ? "off" : after ? "after" : step ? "ready" : "pending",
    };
  });
  const implied = stepOf.get(null);
  if (implied) {
    columns.push({
      key: IMPLIED_COLUMN,
      turn: null,
      scene: null,
      step: implied,
      state: "ready",
    });
  }
  return columns;
}

export interface ColumnGroup {
  readonly key: string;
  readonly scene: Scene | null;
  readonly columns: readonly Column[];
}

// Các cột liền nhau cùng cảnh nằm dưới một ô chung; khi Timeline tắt thì gom theo Chương.
export function columnGroups(
  columns: readonly Column[],
  byChapter: boolean,
): readonly ColumnGroup[] {
  const groups: { key: string; scene: Scene | null; columns: Column[] }[] = [];
  const place = (scene: Scene | null) =>
    byChapter ? scene?.chapter_no : scene?.scene_id;
  for (const column of columns) {
    const last = groups.at(-1);
    if (last && last.scene && place(last.scene) === place(column.scene)) {
      last.columns.push(column);
    } else {
      groups.push({ key: column.key, scene: column.scene, columns: [column] });
    }
  }
  return groups;
}

// Lượt đang tắt hay sau điểm kết thúc không có câu trả lời để xem.
export function isCounted({ state }: Column): boolean {
  return state !== "off" && state !== "after";
}

// Trống khi điểm kết thúc đứng trước mọi lượt: lúc đó ai cũng chưa rõ.
export function lastReady(columns: readonly Column[]): Column | undefined {
  return (
    columns.findLast(({ state }) => state === "ready") ??
    columns.findLast(({ state }) => state !== "after")
  );
}

export interface HistoryEntry {
  readonly column: Column;
  readonly cell: Cell;
  // Chỉ điều thể hiện đổi, tin thật giữ nguyên.
  readonly onlyShown: boolean;
}

// Các lượt làm câu trả lời của một người đổi, đọc bằng cách so hai cột liền nhau.
export function historyOf(
  columns: readonly Column[],
  person: number,
): readonly HistoryEntry[] {
  const entries: HistoryEntry[] = [];
  let previous: Cell | undefined;
  for (const column of columns) {
    const cell = column.step?.cells[person];
    if (!cell) continue;
    const code = verdictCode(cell.verdict);
    const changed = previous
      ? !sameCell(previous, cell)
      : code !== "unknown" && code !== "unaware";
    if (changed) {
      entries.push({
        column,
        cell,
        // Người đang giả vờ mà thấy bằng chứng cũng chỉ đổi điều thể hiện, nhưng đó không phải lượt giả vờ.
        onlyShown:
          column.turn?.kind === "pretend" &&
          !!previous &&
          sameHeld(previous.held, cell.held) &&
          previous.level === cell.level &&
          previous.basis === cell.basis,
      });
    }
    previous = cell;
  }
  return entries;
}

export type PersonRole = "any" | "right" | "wrong" | "speak";
export type SortKey = "created" | "latest";
export type GroupKey = "none" | "status" | "person";

export interface Filters {
  readonly status: "all" | ShownStatus;
  readonly person: string;
  readonly role: PersonRole;
  // Số Chương, trống là không giới hạn.
  readonly from: string;
  readonly to: string;
}

export const NO_FILTERS: Filters = {
  status: "all",
  person: "",
  role: "any",
  from: "",
  to: "",
};

export function isFiltering(filters: Filters): boolean {
  return (
    filters.status !== "all" ||
    filters.person !== "" ||
    filters.role !== "any" ||
    filters.from !== "" ||
    filters.to !== ""
  );
}

const RIGHT: readonly VerdictCode[] = [
  "known",
  "partial",
  "right_for_wrong_reason",
  "doubt_right",
];
const WRONG: readonly VerdictCode[] = ["wrong", "hard_wrong", "doubt_wrong"];
const SPEAKING: readonly TurnKind[] = ["say", "rebut", "propaganda", "pretend"];

export function summaryOf(proposition: PropositionView): Summary {
  if (proposition.summary) return proposition.summary;
  const { turns, table, participants } = proposition;
  const verdicts = new Map(
    table.steps
      .at(-1)
      ?.cells.map(({ verdict }, index) => [table.people[index], verdict]),
  );
  const speakers = new Set(
    turns
      .filter(({ hidden, kind }) => !hidden && SPEAKING.includes(kind))
      .flatMap(({ from }) => from),
  );
  return {
    turn_count: turns.length,
    places: [...new Set(turns.map(({ scene_id }) => scene_id))],
    latest: turns.at(-1)?.scene_id ?? null,
    people: new Set([
      ...participants,
      ...[...verdicts]
        .filter(([, verdict]) => verdict !== "unaware")
        .map(([person]) => person),
      ...speakers,
      READER,
    ]),
    speakers,
    verdicts,
  };
}

// Người của một mệnh đề theo từng vai của câu lọc (A8 mục 2). Chỉ bản mẫu tự xét hai vai «biết đúng», «tin sai»; kho thật
// hỏi lõi, xem `Board.standing`.
function peopleByRole(
  proposition: PropositionView,
  role: PersonRole,
): ReadonlySet<string> {
  const { people, speakers, verdicts } = summaryOf(proposition);
  if (role === "any") return people;
  if (role === "speak") return speakers;
  const wanted = role === "right" ? RIGHT : WRONG;
  return new Set(
    [...verdicts]
      .filter(([, verdict]) => wanted.includes(verdictCode(verdict)))
      .map(([person]) => person),
  );
}

export function membersOf(proposition: PropositionView): ReadonlySet<string> {
  return summaryOf(proposition).people;
}

function chaptersOf(
  proposition: PropositionView,
  scenes: ReadonlyMap<string, Scene>,
): readonly number[] {
  const { places, chapters } = summaryOf(proposition);
  if (chapters?.length) return chapters.map(({ no }) => no);
  return (places.length ? places : [proposition.start_scene_id]).flatMap(
    (id) => scenes.get(id)?.chapter_no ?? [],
  );
}

export function filterPropositions(
  board: Board,
  filters: Filters,
): readonly PropositionView[] {
  const scenes = new Map(board.scenes.map((scene) => [scene.scene_id, scene]));
  const from = filters.from === "" ? -Infinity : Number(filters.from);
  const to = filters.to === "" ? Infinity : Number(filters.to);
  return board.propositions.filter((proposition) => {
    if (filters.status !== "all" && statusOf(proposition) !== filters.status) {
      return false;
    }
    const judged = filters.role === "right" || filters.role === "wrong";
    if (judged && board.standing) {
      if (!board.standing.has(proposition.proposition_id)) return false;
    } else {
      const people = peopleByRole(proposition, filters.role);
      if (filters.person ? !people.has(filters.person) : people.size === 0) {
        return false;
      }
    }
    if (filters.from === "" && filters.to === "") return true;
    return chaptersOf(proposition, scenes).some(
      (chapter) => chapter >= from && chapter <= to,
    );
  });
}

// Mới nhất đứng trước: theo giờ tạo, hoặc theo chỗ kể của lượt sau cùng.
export function sortPropositions(
  propositions: readonly PropositionView[],
  scenes: readonly Scene[],
  sort: SortKey,
): readonly PropositionView[] {
  const order = new Map(scenes.map(({ scene_id }, index) => [scene_id, index]));
  const latest = (proposition: PropositionView) =>
    order.get(summaryOf(proposition).latest ?? "") ?? -1;
  return [...propositions].sort(
    (left, right) =>
      (sort === "latest" ? latest(right) - latest(left) : 0) ||
      right.created_utc_ms - left.created_utc_ms,
  );
}

export interface PropositionGroup {
  readonly key: string;
  readonly propositions: readonly PropositionView[];
}

export function groupPropositions(
  propositions: readonly PropositionView[],
  people: readonly Person[],
  group: GroupKey,
): readonly PropositionGroup[] {
  if (group === "none") return [{ key: "", propositions }];
  if (group === "status") {
    return (["open", "reopen", "closed"] as const)
      .map((status) => ({
        key: status,
        propositions: propositions.filter((item) => statusOf(item) === status),
      }))
      .filter((item) => item.propositions.length > 0);
  }
  const members = new Map(
    propositions.map((item) => [item.proposition_id, membersOf(item)]),
  );
  return people
    .map(({ id }) => ({
      key: id,
      propositions: propositions.filter((item) =>
        members.get(item.proposition_id)?.has(id),
      ),
    }))
    .filter((item) => item.propositions.length > 0);
}

// Đáp án trùng khi chỉ khác hoa thường, cả khi gõ lẫn khi chọn từ Wiki.
export function answerKey(text: string): string {
  return text.toLowerCase();
}

// Lõi báo trùng câu hỏi: kèm mệnh đề đã có để hộp mở được nó.
export class DuplicateQuestion extends Error {
  readonly proposition_id: string;

  constructor(proposition_id: string) {
    super("duplicate question");
    this.proposition_id = proposition_id;
  }
}

// Tập đáp án cuối sau khi chọn hay bỏ một đáp án; lõi nhận cả tập.
export function finalsWith(
  answers: readonly Answer[],
  answerId: string,
  final: boolean,
): readonly string[] {
  return answers
    .filter(({ answer_id, is_final }) =>
      answer_id === answerId ? final : is_final,
    )
    .map(({ answer_id }) => answer_id);
}

// Việc chỉ có trên kho thật. Bản mẫu không có nên các nút của chúng không hiện.
export interface LiveActions {
  readonly saveNote: (id: string, note: string) => Promise<void>;
  readonly moveTurn: (
    id: string,
    turnId: string,
    sceneId: string,
  ) => Promise<void>;
  // Ẩn hay hiện một lượt mất cảnh ở dải của nó.
  readonly putAway: (id: string, turnId: string, hidden: boolean) => void;
  readonly addAnswer: (id: string, source: AnswerSource) => Promise<void>;
  readonly reviseAnswer: (
    id: string,
    answerId: string,
    text: string,
  ) => Promise<void>;
  readonly removeAnswer: (id: string, answerId: string) => void;
  readonly copyProfile: CopyProfile;
  // Câu đã có ở mệnh đề khác thì ném `DuplicateQuestion`.
  readonly saveQuestion: (id: string, question: string) => Promise<void>;
  readonly addPerson: (id: string, profileId: string) => Promise<void>;
  readonly removePerson: (id: string, profileId: string) => Promise<void>;
  readonly editTurn: (
    id: string,
    turnId: string,
    fields: TurnFields,
  ) => Promise<void>;
  // Đổi chỗ với việc đứng ngay trước hay ngay sau, cùng chỗ đang lưu.
  readonly stepTurn: (id: string, turnId: string, by: -1 | 1) => Promise<void>;
  readonly archive: (id: string) => Promise<boolean>;
  // Vắng khi màn không nằm trong Soạn thảo.
  readonly openScene?: (sceneId: string) => void;
}

export type AnswerSource =
  | { readonly text: string }
  | { readonly profile_id: string; readonly name: string };

// Chép hồ sơ Dùng chung thành hồ sơ riêng của Truyện, trả ID bản sao. Truyện đã có `uses` chỗ nối với hồ sơ đó thì hỏi
// `confirm` trước; tác giả không đồng ý thì trả `null`, không ghi gì.
export type CopyProfile = (
  profileId: string,
  confirm: (uses: number) => Promise<boolean>,
) => Promise<string | null>;

// Hàm `PropositionsTab` mở ra cho nơi gọi, dùng sau một lượt Hoàn tác.
export interface FocusReturn {
  readonly returnFocus: (part: "closing" | "heading") => Promise<void>;
}

// Nháp của hộp Thêm lượt, Sửa lượt. `answer` là giá trị của ô chọn, có dấu «Không phải».
export interface TurnDraft {
  readonly kind: TurnKind;
  readonly scene_id?: string;
  readonly from: readonly string[];
  readonly to: readonly string[];
  readonly reactions: Readonly<Record<string, Reaction>>;
  readonly answer: string;
  readonly implies_open: boolean;
  readonly implied_id: string;
  readonly implied_answer: string;
  readonly quote: string;
  // Chỗ người nhận đã biết từ trước, trống là không có.
  readonly known_at: string;
}

// Câu lọc, cách xếp và cách nhóm được nhớ theo Truyện (HD-202).
export interface ListView {
  readonly filters: Filters;
  readonly sort: SortKey;
  readonly group: GroupKey;
}

// Chỗ đứng trước chỗ câu hỏi bắt đầu thì chưa ghi việc được.
export function isBeforeStart(
  scenes: readonly Scene[],
  sceneId: string,
  startId: string,
  byChapter: boolean,
): boolean {
  const at = scenes.findIndex(({ scene_id }) => scene_id === sceneId);
  const start = scenes.findIndex(({ scene_id }) => scene_id === startId);
  if (at < 0 || start < 0) return false;
  return byChapter
    ? scenes[at].chapter_no < scenes[start].chapter_no
    : at < start;
}

// Hai câu hỏi trùng khi chỉ khác hoa thường, dấu câu cuối và khoảng trắng thừa, như `m06_prop/validation.rs`.
export function questionKey(question: string): string {
  return question
    .replace(/[\p{P}\s]+$/u, "")
    .trim()
    .split(/\s+/u)
    .join(" ")
    .normalize("NFC")
    .toLowerCase();
}

export function findDuplicate(
  propositions: readonly PropositionView[],
  question: string,
): PropositionView | undefined {
  const key = questionKey(question);
  return key === ""
    ? undefined
    : propositions.find((item) => questionKey(item.question) === key);
}

// Chỗ đứng của lượt mới: sau mọi lượt ở cùng cảnh hoặc cảnh trước.
export function insertTurn(
  turns: readonly Turn[],
  turn: Turn,
  scenes: readonly Scene[],
): readonly Turn[] {
  const order = (id: string) =>
    scenes.findIndex(({ scene_id }) => scene_id === id);
  const index = turns.findIndex(
    ({ scene_id }) => order(scene_id) > order(turn.scene_id),
  );
  return index < 0 ? [...turns, turn] : turns.toSpliced(index, 0, turn);
}

export function sameTurn(left: TurnFields, right: TurnFields): boolean {
  const people = (ids: readonly string[]) => [...ids].sort().join(" ");
  const recipients = ({ to }: TurnFields) =>
    people(to.map(({ subject, reaction }) => `${subject}:${reaction}`));
  const answer = ({ answer }: TurnFields) =>
    answer ? `${answer.answer_id}:${answer.negated}` : "";
  return (
    left.scene_id === right.scene_id &&
    left.kind === right.kind &&
    people(left.from) === people(right.from) &&
    recipients(left) === recipients(right) &&
    answer(left) === answer(right) &&
    left.implication?.answer_id === right.implication?.answer_id &&
    left.implication?.proposition_id === right.implication?.proposition_id
  );
}

// Cột cuối cùng không quá Chương đang tính tới; Chương trống là cuối truyện.
export function lastReadyBy(
  columns: readonly Column[],
  chapterNo: number | null,
): Column | undefined {
  return lastReady(
    chapterNo === null
      ? columns
      : columns.filter(({ scene }) => (scene?.chapter_no ?? 0) <= chapterNo),
  );
}

// Điều một người đang giữ ngay trước khi ghi một việc mới ở `sceneId`: việc mới đứng cuối chỗ đó.
export function heldBefore(
  { table, turns }: PropositionView,
  scenes: readonly Scene[],
  sceneId: string,
  person: string,
  skipped?: string,
): Cell | undefined {
  const order = new Map(scenes.map(({ scene_id }, index) => [scene_id, index]));
  const limit = order.get(sceneId) ?? -1;
  // Sửa một việc thì tính tới ngay trước chính việc đó.
  const end = turns.findIndex(({ turn_id }) => turn_id === skipped);
  const earlier = new Set(
    turns
      .filter(
        ({ scene_id }, index) =>
          (order.get(scene_id) ?? Infinity) <= limit &&
          (end < 0 || scene_id !== sceneId || index < end),
      )
      .map(({ turn_id }) => turn_id),
  );
  return table.steps.findLast(
    ({ turn_id }) =>
      turn_id !== null && turn_id !== skipped && earlier.has(turn_id),
  )?.cells[table.people.indexOf(person)];
}

// Phản ứng chọn sẵn của Độc giả: đang biết mà nghe điều trái lại thì không tin; để «Tin» thì lõi đổi «Biết» thành «Tin sai».
export function readerReaction(
  cell: Cell | undefined,
  spoken: SpokenAnswer | null,
  answers: readonly Answer[],
): Reaction {
  if (!cell || !spoken || verdictCode(cell.verdict) !== "known")
    return "believe";
  const { held } = cell;
  if (held === "unknown") return "believe";
  const isTrue = answers.some(
    ({ answer_id, is_final }) => is_final && answer_id === spoken.answer_id,
  );
  // Đang biết tức là điều đang giữ đúng với đáp án cuối, nên chỉ cần xét lời có trái đáp án cuối không.
  return isTrue === spoken.negated ? "disbelieve" : "believe";
}

// Hai việc ghi cùng lúc ở hàng 12: người trong truyện biết từ trước, Độc giả biết khi truyện kể lại. Lõi không giữ liên hệ
// này, nên nhận ra bằng nội dung giống nhau. Trả việc kia của `turn`.
export function toldPair(
  turns: readonly Turn[],
  turn: Turn,
): { readonly turn: Turn; readonly told: boolean } | null {
  const onlyReader = ({ to }: Turn) =>
    to.length === 1 && to[0].subject === READER;
  const withoutReader = ({ to }: Turn) =>
    to.every(({ subject }) => subject !== READER);
  const content = ({ kind, from, answer, implication, quote }: Turn) =>
    JSON.stringify([
      kind,
      from,
      answer && [answer.answer_id, answer.negated],
      implication && [implication.proposition_id, implication.answer_id],
      quote,
    ]);
  const at = turns.indexOf(turn);
  const same = (other: Turn) =>
    other.scene_id !== turn.scene_id && content(other) === content(turn);
  if (withoutReader(turn)) {
    const later = turns
      .slice(at + 1)
      .find((other) => onlyReader(other) && same(other));
    return later ? { turn: later, told: true } : null;
  }
  if (!onlyReader(turn)) return null;
  const earlier = turns
    .slice(0, at)
    .findLast((other) => withoutReader(other) && same(other));
  return earlier ? { turn: earlier, told: false } : null;
}

// Các việc gắn cả Chương trong khi Chương đã chia cảnh, gom theo Chương (hàng 11 của P-F34).
export function wholeChapterTurns(
  { turns }: PropositionView,
  scenes: readonly Scene[],
): readonly { readonly scene: Scene; readonly turns: readonly Turn[] }[] {
  return scenes
    .filter(({ whole }) => whole)
    .map((scene) => ({
      scene,
      turns: turns.filter(({ scene_id }) => scene_id === scene.scene_id),
    }))
    .filter((group) => group.turns.length > 0);
}

// Người không có trong việc nào thì bớt được.
export function isIdle(
  { turns, lost = [] }: PropositionView,
  person: string,
): boolean {
  return ![...turns, ...lost].some(
    ({ from, to }) =>
      from.includes(person) || to.some(({ subject }) => subject === person),
  );
}

// Việc đứng cạnh để đổi thứ tự. `barrier`: việc kế bên cùng Chương mà thuộc cảnh khác, chỉ gặp khi Timeline tắt.
export function neighbourTurn(
  turns: readonly Turn[],
  turnId: string,
  by: -1 | 1,
): { readonly turn: Turn | null; readonly barrier: boolean } {
  const at = turns.findIndex(({ turn_id }) => turn_id === turnId);
  const next: Turn | undefined = at < 0 ? undefined : turns[at + by];
  if (!next || next.scene_id !== turns[at].scene_id)
    return { turn: null, barrier: false };
  const same = next.stored_scene === turns[at].stored_scene;
  return { turn: same ? next : null, barrier: !same };
}
