// Lượt ghi và Hoàn tác có thể sống lâu hơn màn vừa mở. Khóa theo việc cho tới khi nhận kết quả.
import { SvelteMap } from "svelte/reactivity";
import type { AppCommands } from "../../bridge/app-commands";
import { newOpId } from "../../bridge/commands";
import { t } from "../../i18n/translate";
import { showToast } from "../../shell/toast";
import { PARAMS } from "../../types/gen/params";
import { TIMED_OUT, withDeadline } from "../../bridge/deadline";
import { toAppError } from "../../workspace/autosave";
import type { ReviewState } from "./queue";

type Completion = (
  id: string,
  state: ReviewState,
  error?: string,
) => Promise<void>;
export const pending = new SvelteMap<string, ReviewState>();
export const observers = new Map<string, Completion>();
let vault = Symbol();
export function resetWrites() {
  vault = Symbol();
  pending.clear();
  observers.clear();
}

export async function resolveItem(
  app: AppCommands,
  scope: string,
  id: string,
  previous: ReviewState,
  state: ReviewState,
  undo = false,
  session = vault,
) {
  if (session !== vault || pending.has(id) || app.readOnly()) return;
  const req = {
    op_id: newOpId(),
    item_id: id,
    expected_state: previous,
    state,
  };
  pending.set(id, state);
  let error: string | undefined;
  for (let resend = 0; resend <= PARAMS.luu.gui_lai_toi_da; resend++) {
    try {
      const result = await withDeadline(app.libReviewResolve(req));
      error = result === TIMED_OUT ? "op.timeout" : undefined;
    } catch (reason) {
      error = toAppError(reason).code;
    }
    if (session !== vault) return;
    if (error !== "op.timeout") break;
  }
  const refresh = observers.get(scope);
  // Lõi đã trả lời. Hoàn tác được phép gửi ngay, dù lượt đọc lại còn đang chờ.
  pending.delete(id);
  if (error === undefined) {
    const message = undo
      ? state === "open"
        ? "undone_open"
        : "undone"
      : state === "open"
        ? "reopened"
        : state === "dismissed"
          ? "dismissed"
          : "closed";
    showToast({
      message: t(`review_queue.toast.${message}`),
      onundo: undo
        ? undefined
        : () =>
            void resolveItem(app, scope, id, state, previous, true, session),
    });
  } else if (!refresh) showToast({ message: t(errorMessage(error)) });
  await refresh?.(id, state, error);
}

export function errorMessage(code: string) {
  if (code === "conflict.stale") return "review_queue.error.stale";
  if (code === "notfound.archived") return "review_queue.error.archived";
  return "review_queue.error.write";
}
