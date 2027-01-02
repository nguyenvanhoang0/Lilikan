// Cửa duy nhất của nút «Hoàn tác» cho lượt đổi cấu trúc ở `library/`, `structure/`, `archive/` (phiếu P-F74). Lượt đi
// qua đây vừa hiện thông báo vừa vào danh sách nhớ của phiên, để Ctrl+Z ngoài vùng gõ gọi đúng hàm mà nút gọi.
// `structure-undo.test.js` chặn chỗ gọi thẳng `showToast` kèm `onundo`. Danh sách chỉ ở trong bộ nhớ.
import { t } from "../i18n/translate";
import type { StoryId } from "../types/gen/StoryId";
import { PARAMS } from "../types/gen/params";
import { dismissToast, showToast, type ToastRequest } from "./toast";

export interface TurnHome {
  // `null`: mục của Thư viện, không thuộc Truyện nào.
  readonly story: StoryId | null;
  // Làm ở một trang của Thư viện, nên Ctrl+Z ở Thư viện cũng tới được.
  readonly inLibrary: boolean;
}

// Trang đang đứng: trang Truyện, trang Quyển của một Truyện, hoặc Thư viện.
export type UndoPlace = StoryId | "library";

type Notice = Omit<ToastRequest, "onundo" | "undoKey">;
// Gọi khi chưa hoàn tác được mà gửi lại được: hiện `notice` kèm nút, và lượt về đúng chỗ cũ trong danh sách.
export type OfferAgain = (notice: Notice) => void;

interface Turn {
  // `null`: màn mẫu, chỉ có thông báo.
  readonly home: TurnHome | null;
  readonly ids: readonly string[];
  // Thứ tự đã làm.
  readonly order: number;
  // Lần mở kho mà lượt này thuộc về.
  readonly session: number;
  // Chữ thay cho việc hoàn tác, ở lượt không có đường hoàn tác.
  readonly blocked: string | null;
  readonly undo: () => Promise<void>;
  // Đang chờ bấm. Bấm nút rồi bấm phím chỉ chạy một lần.
  open: boolean;
}

let turns: Turn[] = [];
let made = 0;
let session = 0;
// Lượt của thông báo đang hiện, kể cả của màn mẫu.
let shown: { turn: Turn; toast: ToastRequest } | null = null;
// Các lượt hoàn tác chạy lần lượt: lần bấm sau phải thấy kết quả của lần trước.
let queue: Promise<void> = Promise.resolve();
const writing = new Set<Promise<unknown>>();
const watchers = new Set<(home: TurnHome) => void>();

function forget(turn: Turn): void {
  turns = turns.filter((item) => item !== turn);
}

function remember(turn: Turn): void {
  if (turn.home === null || turn.session !== session) return;
  const { story } = turn.home;
  turns = [...turns.filter((item) => item !== turn), turn].sort(
    (a, b) => a.order - b.order,
  );
  const own = turns.filter((item) => item.home?.story === story);
  if (own.length > PARAMS.cua_so.luot_hoan_tac_nho && own[0]) forget(own[0]);
}

function newTurn(
  home: TurnHome | null,
  ids: readonly string[],
  blocked: string | null,
  undo: (again: OfferAgain) => Promise<void>,
): Turn {
  made += 1;
  const turn: Turn = {
    home,
    ids,
    order: made,
    session,
    blocked,
    undo: () => undo((notice) => offer(turn, notice)),
    open: true,
  };
  return turn;
}

function offer(turn: Turn, notice: Notice): void {
  turn.open = true;
  remember(turn);
  const toast = showToast({
    ...notice,
    undoKey: turn.home !== null,
    onundo: () => {
      if (take(turn)) void inQueue(() => run(turn));
    },
  });
  shown = { turn, toast };
}

function inQueue(job: () => Promise<void>): Promise<void> {
  const done = queue.then(job);
  queue = done.catch(() => undefined);
  return done;
}

// `true` đúng một lần cho mỗi lần được hiện.
function take(turn: Turn): boolean {
  if (!turn.open) return false;
  turn.open = false;
  forget(turn);
  return true;
}

async function run(turn: Turn): Promise<void> {
  await turn.undo();
  const { home } = turn;
  if (home) for (const watcher of watchers) watcher(home);
}

// Hiện thông báo có «Hoàn tác» và nhớ lượt vừa làm. `undo` tự báo kết quả. `ids`: các mục của lượt, cho `dropUndo`.
export function offerUndo(
  home: TurnHome | null,
  notice: Notice,
  undo: (again: OfferAgain) => Promise<void>,
  ids: readonly string[] = [],
): void {
  offer(newTurn(home, ids, null, undo), notice);
}

// Nhớ một lượt mà không hiện gì, cho việc không có thông báo như đổi tên.
export function rememberUndo(
  home: TurnHome,
  undo: (again: OfferAgain) => Promise<void>,
): void {
  remember(newTurn(home, [], null, undo));
}

// Dấu chặn cho lượt không hoàn tác được: Ctrl+Z nói `message` một lần thay vì lặng lẽ tới lượt trước đó.
export function blockUndo(home: TurnHome, message: string): void {
  remember(newTurn(home, [], message, () => Promise.resolve()));
}

// Đổi chữ của thông báo đang hiện mà giữ nguyên nút «Hoàn tác» của nó.
export function replaceNotice(
  previous: ToastRequest | null,
  next: Notice,
): void {
  const turn = shown?.toast === previous ? shown?.turn : undefined;
  const { onundo, undoKey = false } = previous ?? {};
  const toast = showToast({ ...next, ...(onundo && { onundo, undoKey }) });
  if (turn) shown = { turn, toast };
}

// Các mục đã bị xóa vĩnh viễn: lượt có chúng không còn gì để hoàn tác.
export function dropUndo(ids: readonly string[]): void {
  const gone = (turn: Turn) => turn.ids.some((id) => ids.includes(id));
  turns = turns.filter((turn) => !gone(turn));
  if (!shown || !gone(shown.turn)) return;
  dismissToast(shown.toast);
  shown = null;
}

// Lượt ghi đang chạy mà chưa có thông báo. Ctrl+Z bấm ngay sau đó đợi nó, để không hoàn tác nhầm lượt trước.
export function whileWriting<T>(write: Promise<T>): Promise<T> {
  writing.add(write);
  const done = () => writing.delete(write);
  write.then(done, done);
  return write;
}

const reaches = ({ home }: Turn, place: UndoPlace): boolean =>
  place === "library" ? home?.inLibrary === true : home?.story === place;

// Hoàn tác lượt gần nhất của trang đang đứng.
export function undoLast(place: UndoPlace): Promise<void> {
  return inQueue(async () => {
    // Xong lượt đọc thì lượt ghi kế của cùng việc mới vào `writing`.
    while (writing.size > 0) await Promise.allSettled(writing);
    const turn = turns.findLast((item) => reaches(item, place));
    if (!turn || !take(turn)) {
      showToast({ message: t("shell.undo.empty") });
      return;
    }
    if (turn.blocked === null) await run(turn);
    else showToast({ message: turn.blocked });
  });
}

// Gọi sau mỗi lượt hoàn tác, dù bấm phím hay bấm nút. Trả hàm thôi nghe.
export function onUndone(watcher: (home: TurnHome) => void): () => void {
  watchers.add(watcher);
  return () => watchers.delete(watcher);
}

// Mỗi lần mở kho bắt đầu danh sách mới: hai kho có thể dùng chung ID Truyện.
export function clearUndo(): void {
  session += 1;
  turns = [];
}

const TYPING =
  "textarea, select, [contenteditable]:not([contenteditable='false']), input:not([type='radio'], [type='checkbox'], [type='button'], [type='submit'], [type='range'], [type='color'])";

// Ctrl+Z ở đây có phải của trang không: ngoài vùng gõ, không đang ghép chữ, không có hộp hay menu đang mở.
export function isUndoKey(event: KeyboardEvent): boolean {
  return (
    event.ctrlKey &&
    !event.shiftKey &&
    !event.altKey &&
    !event.metaKey &&
    event.key.toLowerCase() === "z" &&
    !event.isComposing &&
    event.keyCode !== 229 &&
    !event.defaultPrevented &&
    !(event.target instanceof Element && event.target.closest(TYPING)) &&
    !globalThis.document.querySelector(
      "dialog[open], :popover-open:not([data-icon-tip])",
    )
  );
}
