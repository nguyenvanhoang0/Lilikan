// Lượt Duyệt nhanh (phiếu P-B69), theo luật của lõi P-M26: một lượt gồm một phạm vi và một vòng đời, danh sách
// chốt lúc bắt đầu, hoàn tác lùi từng bước. Hàm thuần, trả bản mới.
import type { Idea, Lifecycle } from "./ideas";

export type ReviewAction = "keep" | "later" | "skip" | "archive";

export interface TriageStep {
  readonly idea_id: string;
  readonly action: ReviewAction;
  readonly before: Pick<Idea, "lifecycle_code" | "archived">;
  // Mốc sửa của ý ngay sau khi chấm: khác mốc này nghĩa là ý đã đổi ở nơi khác.
  readonly after_utc_ms: number;
}

export interface TriageRun {
  readonly scope_id: string;
  readonly lifecycle: Lifecycle;
  readonly queue: readonly string[];
  readonly position: number;
  readonly steps: readonly TriageStep[];
}

export interface TriageCard {
  readonly idea: Idea;
  // Số thứ tự trong lượt, từ 1.
  readonly number: number;
}

interface Written {
  readonly ideas: readonly Idea[];
  readonly run: TriageRun;
}

export type UndoResult =
  | ({ readonly kind: "done" } & Written)
  // Ý đã đổi hoặc không còn: không ghi gì. `lifecycle` là vòng đời ý sẽ về nếu ép hoàn tác.
  | {
      readonly kind: "changed";
      readonly title: string;
      readonly lifecycle: Lifecycle;
    }
  | { readonly kind: "gone" };

const matches = (idea: Idea, scopeId: string, lifecycle: Lifecycle) =>
  idea.scope_id === scopeId &&
  !idea.archived &&
  idea.lifecycle_code === lifecycle;

export function startRun(
  ideas: readonly Idea[],
  scope_id: string,
  lifecycle: Lifecycle,
): TriageRun {
  return {
    scope_id,
    lifecycle,
    queue: ideas
      .filter((idea) => matches(idea, scope_id, lifecycle))
      .map((idea) => idea.id),
    position: 0,
    steps: [],
  };
}

// Đọc bản mới nhất của từng ý; ý không còn khớp lượt (sửa ở nơi khác) thì đi qua, không báo lỗi.
export function currentCard(
  ideas: readonly Idea[],
  run: TriageRun,
): TriageCard | undefined {
  for (let index = run.position; index < run.queue.length; index += 1) {
    const idea = ideas.find((item) => item.id === run.queue[index]);
    if (idea && matches(idea, run.scope_id, run.lifecycle))
      return { idea, number: index + 1 };
  }
  return undefined;
}

// Lượt dở: đã chấm ít nhất một thẻ và còn thẻ.
export function isUnfinished(ideas: readonly Idea[], run: TriageRun): boolean {
  return run.steps.length > 0 && currentCard(ideas, run) !== undefined;
}

const replace = (ideas: readonly Idea[], next: Idea) =>
  ideas.map((item) => (item.id === next.id ? next : item));

export function gradeCard(
  ideas: readonly Idea[],
  run: TriageRun,
  action: ReviewAction,
  now: number,
): Written | undefined {
  const card = currentCard(ideas, run);
  if (!card) return undefined;
  const { idea, number } = card;
  const graded: Idea =
    action === "skip"
      ? idea
      : action === "archive"
        ? { ...idea, archived: true, updated_utc_ms: now }
        : { ...idea, lifecycle_code: action, updated_utc_ms: now };
  const step: TriageStep = {
    idea_id: idea.id,
    action,
    before: { lifecycle_code: idea.lifecycle_code, archived: idea.archived },
    after_utc_ms: graded.updated_utc_ms,
  };
  return {
    ideas: replace(ideas, graded),
    run: { ...run, position: number, steps: [...run.steps, step] },
  };
}

// `force` như của lõi: ý đã đổi thì ghi đè, ý không còn thì chỉ lùi vị trí.
export function undoStep(
  ideas: readonly Idea[],
  run: TriageRun,
  now: number,
  force = false,
): UndoResult | undefined {
  const step = run.steps.at(-1);
  if (!step) return undefined;
  const back: TriageRun = {
    ...run,
    position: run.queue.indexOf(step.idea_id),
    steps: run.steps.slice(0, -1),
  };
  // Bỏ qua không ghi gì vào ý, nên hoàn tác chỉ lùi vị trí.
  if (step.action === "skip") return { kind: "done", ideas, run: back };
  const idea = ideas.find((item) => item.id === step.idea_id);
  if (!idea)
    return force ? { kind: "done", ideas, run: back } : { kind: "gone" };
  if (!force && idea.updated_utc_ms !== step.after_utc_ms)
    return {
      kind: "changed",
      title: idea.title,
      lifecycle: step.before.lifecycle_code,
    };
  return {
    kind: "done",
    ideas: replace(ideas, { ...idea, ...step.before, updated_utc_ms: now }),
    run: back,
  };
}

type KeyPress = Pick<
  KeyboardEvent,
  "key" | "ctrlKey" | "shiftKey" | "altKey" | "metaKey"
>;

const ACTION_KEYS: Readonly<Record<string, ReviewAction>> = {
  g: "keep",
  s: "later",
  a: "archive",
};

export function actionForKey(event: KeyPress): ReviewAction | undefined {
  if (event.ctrlKey || event.altKey || event.metaKey) return undefined;
  if (event.key === "ArrowRight") return event.shiftKey ? undefined : "skip";
  return ACTION_KEYS[event.key.toLowerCase()];
}

export function isUndoKey(event: KeyPress): boolean {
  return (
    event.key.toLowerCase() === "z" &&
    event.ctrlKey &&
    !event.shiftKey &&
    !event.altKey &&
    !event.metaKey
  );
}
