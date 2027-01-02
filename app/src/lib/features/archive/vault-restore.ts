// Khôi phục và hoàn tác trên kho thật (phiếu P-E20). `op_id` của từng bước đặt sẵn trong lệnh, nên gửi lại sau khi mất
// phản hồi vẫn là một lượt ghi (MHT-06).
import type { AppCommands } from "../../bridge/app-commands";
import { newOpId } from "../../bridge/commands";
import { answered } from "../../bridge/deadline";
import { isAppError } from "../../bridge/gen/commands";
import { t } from "../../i18n/translate";
import type { ContextId } from "../../types/gen/ContextId";
import type { OpId } from "../../types/gen/OpId";
import type { StoryId } from "../../types/gen/StoryId";
import type { ArchiveRow } from "./archive";

// Trang đang hiện, nhận mục vừa trở lại Lưu trữ hoặc `null`. Lượt ghi xong sau khi tác giả rời rồi mở lại màn thì
// trang mới phải đọc lại.
export const views = new Set<(returned: ArchiveRow | null) => void>();

export interface RestoreStep {
  readonly row: ArchiveRow;
  readonly outside_volume: boolean;
  readonly op_id: OpId;
  readonly undo_op_id: OpId;
}

export interface RestoreCommand {
  readonly key: string;
  readonly steps: readonly RestoreStep[];
  // Số bước lõi đã xác nhận.
  done: number;
}

// Lệnh chưa rõ kết quả. Bấm lại đúng việc đó thì dùng lại lệnh cũ, không tạo `op_id` mới.
export class RestoreCommands {
  readonly #open = new Map<string, RestoreCommand>();

  for(rows: readonly ArchiveRow[], outsideVolume = false): RestoreCommand {
    const key = [...rows.map((row) => row.id), String(outsideVolume)].join("/");
    const command = this.#open.get(key) ?? {
      key,
      steps: rows.map((row) => ({
        row,
        outside_volume: outsideVolume,
        op_id: newOpId(),
        undo_op_id: newOpId(),
      })),
      done: 0,
    };
    this.#open.set(key, command);
    return command;
  }

  close(command: RestoreCommand): void {
    this.#open.delete(command.key);
  }
}

// Cảnh trên Timeline độc lập không thuộc Truyện nào: dùng ngữ cảnh của Thư viện.
async function contextOf(
  app: AppCommands,
  row: ArchiveRow,
): Promise<ContextId> {
  if (row.story_id === null) {
    const { library_context_id } = await answered(
      "libShelfList",
      app.libShelfList({
        offset: 0,
        limit: 1,
        title_filter: null,
        sort: null,
      }),
    );
    if (library_context_id === null)
      throw new Error("library context is missing");
    return library_context_id;
  }
  const { context_id } = await answered(
    "libStoryGet",
    app.libStoryGet({
      story_id: row.story_id as StoryId,
    }),
  );
  return context_id;
}

async function restoreStep(app: AppCommands, step: RestoreStep): Promise<void> {
  const { row, op_id, outside_volume } = step;
  switch (row.kind) {
    case "wiki_profile":
      await answered(
        "wikiProfileRestore",
        app.wikiProfileRestore({ op_id, profile_id: row.id }),
      );
      return;
    case "idea":
      await answered(
        "ideaRestore",
        app.ideaRestore({ op_id, idea_id: row.id }),
      );
      return;
    case "prop_proposition":
      await answered(
        "propRestore",
        app.propRestore({
          op_id,
          context_id: await contextOf(app, row),
          proposition_id: row.id,
        }),
      );
      return;
    case "tl_scene":
      await answered(
        "tlSceneRestore",
        app.tlSceneRestore({
          op_id,
          scene_id: row.id,
          context_id: await contextOf(app, row),
        }),
      );
      return;
    default:
      await answered(
        "vaultRestore",
        app.vaultRestore({ op_id, object_id: row.id, outside_volume }),
      );
  }
}

export async function runRestore(
  app: AppCommands,
  command: RestoreCommand,
): Promise<void> {
  for (const step of command.steps.slice(command.done)) {
    await restoreStep(app, step);
    command.done += 1;
  }
}

// Bước hoàn tác được của lệnh. Quyển chưa có đường hoàn tác an toàn (P-A81): `lib_volume_delete` xóa hẳn Quyển đã rỗng,
// nên lệnh nào có Quyển thì không có Hoàn tác.
export function undoStep(command: RestoreCommand): RestoreStep | null {
  const [step] = command.steps;
  return command.steps.length === 1 && step && step.row.kind !== "volume"
    ? step
    : null;
}

export async function undoRestore(
  app: AppCommands,
  { row, op_id: restored, undo_op_id: op_id }: RestoreStep,
): Promise<void> {
  switch (row.kind) {
    case "wiki_profile":
      await answered(
        "wikiProfileArchive",
        app.wikiProfileArchive({ op_id, profile_id: row.id }),
      );
      return;
    case "idea":
      await answered(
        "ideaArchive",
        app.ideaArchive({ op_id, idea_id: row.id }),
      );
      return;
    case "prop_proposition":
      await answered(
        "propArchive",
        app.propArchive({
          op_id,
          context_id: await contextOf(app, row),
          proposition_id: row.id,
        }),
      );
      return;
    case "tl_scene":
      await answered(
        "tlSceneArchive",
        app.tlSceneArchive({
          op_id,
          scene_id: row.id,
          context_id: await contextOf(app, row),
        }),
      );
      return;
    default:
      await answered(
        "vaultArchive",
        app.vaultArchive({
          op_id,
          object_id: row.id,
          undo_of_op_id: restored,
        }),
      );
  }
}

export const errorCode = (error: unknown): string =>
  isAppError(error) ? error.code : "internal.bug";

export const errorText = (error: unknown): string =>
  t(`loi.${errorCode(error)}`);

// Mục đã đổi ở nơi khác: phải đọc lại danh sách rồi mới làm tiếp được.
export const isChanged = (error: unknown): boolean =>
  ["conflict.state", "notfound.object", "notfound.archived"].includes(
    errorCode(error),
  );

// Lõi đã từ chối dứt khoát, gửi lại cũng vậy. Mọi mã khác, kể cả mất phản hồi, thì Thử lại bằng đúng lệnh cũ.
export const isRefused = (error: unknown): boolean =>
  isChanged(error) ||
  ["vault.read_only", "module.off", "input.invalid"].includes(errorCode(error));
