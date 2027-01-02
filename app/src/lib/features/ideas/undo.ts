// Hoàn tác của một lượt ghi quanh ý (phiếu P-E06, P-F12). Vẫn chạy khi tác giả đã mở ý khác, nên giữ riêng lượt gửi
// và ID ý.
import type { AppCommands } from "../../bridge/app-commands";
import { isAppError } from "../../bridge/gen/commands";
import { t } from "../../i18n/translate";
import { showToast } from "../../shell/toast";
import type { OpId } from "../../types/gen/OpId";
import { message } from "./idea-editor.svelte";
import { withDeadline } from "../../bridge/deadline";
import { PendingOp } from "../../bridge/pending-op";

export type Send = (opId: OpId) => Promise<unknown>;

export function noteOff(api: AppCommands, error: unknown): void {
  if (isAppError(error) && error.code === "module.off")
    api.features.invalidate();
}

async function refusal(api: AppCommands, ideaId: string): Promise<string> {
  try {
    const { idea } = await api.ideaGet({ idea_id: ideaId });
    return t(idea.archived ? "ideas.detail.archived" : "ideas.detail.replaced");
  } catch (error) {
    return message(error);
  }
}

export function offerUndo(
  api: AppCommands,
  reload: (ideaId: string) => Promise<void>,
  note: string,
  ideaId: string,
  send: Send,
): void {
  const op = new PendingOp();
  async function undo(): Promise<void> {
    try {
      await op.run("undo", send);
      await withDeadline(reload(ideaId));
    } catch (error) {
      noteOff(api, error);
      await withDeadline(reload(ideaId));
      const code = isAppError(error) ? error.code : undefined;
      if (code === "conflict.state" || code === "notfound.archived")
        showToast({ message: await refusal(api, ideaId) });
      else showToast({ message: message(error), onundo: () => void undo() });
    }
  }
  showToast({ message: note, onundo: () => void undo() });
}
