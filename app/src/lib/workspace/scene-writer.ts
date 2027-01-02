// Luật gửi lượt ghi cảnh, dùng chung cho tab Timeline và cột Timeline của Soạn thảo (phiếu P-F14, P-C43): lượt chưa rõ
// kết quả gửi lại cùng `op_id`, mọi lượt có hạn chờ, Hoàn tác bằng lệnh ngược.
import type { AppCommands } from "../bridge/app-commands";
import { newOpId } from "../bridge/commands";
import { isAppError } from "../bridge/gen/commands";
import { t } from "../i18n/translate";
import type { ToastRequest } from "../shell/toast";
import { shownName } from "../text/scene-label";
import type { ContextId } from "../types/gen/ContextId";
import type { OpId } from "../types/gen/OpId";
import type { TlSceneUpdateReq } from "../types/gen/TlSceneUpdateReq";
import { answered, message } from "./idea-writes";
import { PendingWrite, type WriteSteps } from "./pending-write";

// Lõi ghi đè cả ba trường khi sửa cảnh, nên nơi lưu luôn nhận đủ ba.
export type SceneFields = Pick<
  TlSceneUpdateReq,
  "title" | "summary" | "type_code"
>;

export interface SceneWriterHost {
  readonly app: Pick<
    AppCommands,
    "tlSceneUpdate" | "tlSceneArchive" | "tlSceneRestore"
  >;
  // Lượt ghi hoặc Hoàn tác vừa lỗi.
  readonly onfailed?: (cause: unknown) => void;
  readonly notify: (request: ToastRequest) => void;
  readonly reload: () => Promise<void>;
  // Hoàn tác xong thì nút vừa bấm đã mất: đưa focus về cảnh.
  readonly reveal?: (sceneId: string) => void;
}

export interface UndoOptions {
  // Chạy khi đã hoàn tác và đọc lại xong.
  readonly after?: () => void;
  // Câu báo khi hoàn tác lỗi; thiếu thì theo mã lỗi.
  readonly say?: (cause: unknown) => string;
}

export interface SceneKey {
  readonly context_id: ContextId;
  readonly scene_id: string;
}

export interface SceneWriter {
  // Lượt trước chưa rõ kết quả thì được gửi lại nguyên vẹn trước khi nội dung mới thành một lượt sửa. `target` là hộp
  // đang ghi: hộp khác thì không nối vào lượt cũ.
  readonly write: <C, R>(
    target: string,
    content: C,
    steps: WriteSteps<C, R>,
  ) => Promise<R>;
  // Lượt mà sửa tiếp cũng là chính lệnh ghi đè đó.
  readonly overwrite: <C>(
    target: string,
    content: C,
    run: (op: OpId, content: C) => Promise<unknown>,
  ) => Promise<unknown>;
  readonly undoable: (
    message: string,
    undo: (op: OpId) => Promise<unknown>,
    options?: UndoOptions,
  ) => void;
  // Bỏ lượt chưa có kết quả.
  readonly forget: () => void;
  readonly saveScene: (
    scene: SceneKey,
    fields: SceneFields,
    before: SceneFields,
  ) => Promise<void>;
  readonly archiveScene: (scene: SceneKey, name: string) => Promise<void>;
}

// Gửi lượt ghi kèm Hoàn tác, dùng chung với cột Timeline của Soạn thảo (phiếu P-F14).
export function sceneWriter({
  app,
  onfailed,
  notify,
  reload,
  reveal,
}: SceneWriterHost): SceneWriter {
  // Lượt ghi của hộp đang mở. Hộp nhắm đích khác là lượt khác, không nối vào lượt cũ.
  let pending: { readonly target: string; readonly write: unknown } | undefined;

  async function write<C, R>(
    target: string,
    content: C,
    steps: WriteSteps<C, R>,
  ): Promise<R> {
    if (pending?.target !== target)
      pending = { target, write: new PendingWrite<C, R>() };
    try {
      const result = await (pending.write as PendingWrite<C, R>).save(
        content,
        steps,
      );
      pending = undefined;
      return result;
    } catch (cause) {
      onfailed?.(cause);
      throw cause;
    }
  }

  // Lượt mà gửi lại hay sửa tiếp đều là cùng một lệnh ghi đè.
  const overwrite = <C>(
    target: string,
    content: C,
    run: (op: OpId, content: C) => Promise<unknown>,
  ): Promise<unknown> =>
    write<C, unknown>(target, content, { first: run, amend: run });

  // Lỗi thử lại được thì giữ nút Hoàn tác và gửi lại cùng `op_id`.
  function undoable(
    text: string,
    undo: (op: OpId) => Promise<unknown>,
    { after, say = message }: UndoOptions = {},
  ): void {
    const op = newOpId();
    const onundo = () => {
      // Lõi im lặng thì nút không được mất hút: quá hạn cũng là lỗi thử lại được.
      void answered("pending write", undo(op))
        .then(
          () => notify({ message: t("timeline.toast.undone") }),
          (cause: unknown) => {
            onfailed?.(cause);
            notify({
              message: say(cause),
              ...(isAppError(cause) && cause.retry ? { onundo } : {}),
            });
          },
        )
        .then(reload)
        .then(after);
    };
    notify({ message: text, onundo });
  }

  async function saveScene(
    scene: SceneKey,
    fields: SceneFields,
    { title, summary, type_code }: SceneFields,
  ): Promise<void> {
    await overwrite(`scene:${scene.scene_id}`, fields, (op_id, content) =>
      app.tlSceneUpdate({ op_id, ...scene, ...content }),
    );
    undoable(
      t("timeline.toast.scene_saved", { name: shownName(fields.title) }),
      (op_id) =>
        app.tlSceneUpdate({ op_id, ...scene, title, summary, type_code }),
      { after: () => reveal?.(scene.scene_id) },
    );
    await reload();
  }

  async function archiveScene(scene: SceneKey, name: string): Promise<void> {
    await overwrite(`archive:${scene.scene_id}`, null, (op_id) =>
      app.tlSceneArchive({ op_id, ...scene }),
    );
    undoable(
      t("timeline.toast.scene_archived", { name }),
      (op_id) => app.tlSceneRestore({ op_id, ...scene }),
      { after: () => reveal?.(scene.scene_id) },
    );
    await reload();
  }

  // Bỏ hộp sau một lượt lỗi: hộp sau là lượt mới, không dùng lại `op_id` cũ.
  function forget(): void {
    pending = undefined;
  }

  return { write, overwrite, undoable, forget, saveScene, archiveScene };
}
