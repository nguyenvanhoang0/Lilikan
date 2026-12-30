<!-- Nối tab Timeline với lõi (phiếu P-E19): đọc lại sau mỗi lượt ghi, gửi lại cùng `op_id`, Hoàn tác bằng lệnh ngược. -->
<script module lang="ts">
  import { newOpId } from "../../bridge/commands";
  import { isAppError } from "../../bridge/gen/commands";
  import { t } from "../../i18n/translate";
  import type { OpId } from "../../types/gen/OpId";
  import { errorText, shownName } from "./labels";
  import type { SceneKey, SceneWriter, SceneWriterHost } from "./live";
  import type { SceneFields } from "./timeline";

  // Gửi lượt ghi kèm Hoàn tác, dùng chung với cột Timeline của Soạn thảo (phiếu P-F14).
  export function sceneWriter({
    app,
    onfailed,
    notify,
    reload,
  }: SceneWriterHost): SceneWriter {
    // Lượt ghi chưa có kết quả: cùng nội dung thì gửi lại cùng `op_id` (MHT-06).
    let pending: { readonly key: string; readonly op: OpId } | undefined;

    // `resent` cho biết lõi có thể đã ghi ở lượt trước.
    async function write<T>(
      content: readonly unknown[],
      run: (op: OpId, resent: boolean) => Promise<T>,
    ): Promise<T> {
      const key = JSON.stringify(content);
      const resent = pending?.key === key;
      const op = resent && pending ? pending.op : newOpId();
      pending = { key, op };
      try {
        const result = await run(op, resent);
        pending = undefined;
        return result;
      } catch (cause) {
        onfailed?.(cause);
        throw cause;
      }
    }

    // Lỗi thử lại được thì giữ nút Hoàn tác và gửi lại cùng `op_id`.
    function undoable(
      message: string,
      undo: (op: OpId) => Promise<unknown>,
    ): void {
      const op = newOpId();
      const onundo = () => {
        void undo(op)
          .then(
            () => notify({ message: t("timeline.toast.undone") }),
            (cause: unknown) => {
              onfailed?.(cause);
              notify({
                message: errorText(cause),
                ...(isAppError(cause) && cause.retry ? { onundo } : {}),
              });
            },
          )
          .then(reload);
      };
      notify({ message, onundo });
    }

    async function saveScene(
      scene: SceneKey,
      fields: SceneFields,
      { title, summary, type_code }: SceneFields,
    ): Promise<void> {
      await write([scene.scene_id, fields], (op_id) =>
        app.tlSceneUpdate({ op_id, ...scene, ...fields }),
      );
      undoable(
        t("timeline.toast.scene_saved", { name: shownName(fields.title) }),
        (op_id) =>
          app.tlSceneUpdate({ op_id, ...scene, title, summary, type_code }),
      );
      await reload();
    }

    async function archiveScene(scene: SceneKey, name: string): Promise<void> {
      await write(["archive", scene.scene_id], (op_id) =>
        app.tlSceneArchive({ op_id, ...scene }),
      );
      undoable(t("timeline.toast.scene_archived", { name }), (op_id) =>
        app.tlSceneRestore({ op_id, ...scene }),
      );
      await reload();
    }

    // Bỏ hộp sau một lượt lỗi: hộp sau là lượt mới, không dùng lại `op_id` cũ.
    function forget(): void {
      pending = undefined;
    }

    return { write, undoable, forget, saveScene, archiveScene };
  }
</script>

<script lang="ts">
  import { onMount, untrack } from "svelte";
  import { appCommands } from "../../bridge/app-commands";
  import {
    dismissToast,
    showToast,
    type ToastRequest,
  } from "../../shell/toast";
  import type { FeatureViewProps } from "../../shell/registry";
  import type { TlNarrativeScene } from "../../types/gen/TlNarrativeScene";
  import Button from "../../ui/basic/Button.svelte";
  import {
    readPlace,
    readTimeline,
    withPlace,
    type OpenTimeline,
  } from "./live";
  import type { ArcChange, BoardChapter, TabPlace } from "./timeline";
  import TimelineTab from "./TimelineTab.svelte";

  interface Props extends FeatureViewProps {
    story: string | null;
    timeline: string | null;
  }

  let { story, timeline, params, onback, onopendoc }: Props = $props();

  const place = untrack(() => readPlace(params));

  const app = appCommands();
  let opened = $state.raw<OpenTimeline | null>();
  let error = $state("");
  let reads = 0;
  let alive = true;
  // Thông báo sống ở vỏ, còn quyền Hoàn tác chỉ sống cùng màn này.
  let undoToast: ToastRequest | undefined;
  // Tạo Timeline cho Truyện là lượt riêng, giữ `op_id` tới khi có kết quả dù tên Arc đã đổi.
  let timelineOp: OpId | undefined;

  const situation = $derived(
    opened === undefined
      ? "loading"
      : app.readOnly()
        ? "read_only"
        : opened && !opened.enabled
          ? "off"
          : "normal",
  );

  // Lỗi đọc giữ bảng cũ trên màn kèm Thử lại; lượt đọc cũ về sau thì bỏ.
  async function load(): Promise<void> {
    const read = ++reads;
    try {
      const next = await readTimeline(app, { story, timeline });
      if (read !== reads) return;
      opened = next;
      error = "";
    } catch (cause) {
      if (read === reads) error = errorText(cause);
    }
  }

  onMount(() => {
    void load();
    return () => {
      alive = false;
      reads += 1;
      if (undoToast) dismissToast(undoToast);
    };
  });

  function current(): OpenTimeline {
    if (!opened) throw new Error("Timeline is not loaded");
    return opened;
  }

  // Tính năng vừa bị tắt ở nơi khác: bỏ kết quả đã nhớ để lượt đọc sau thấy đúng.
  function noticeOff(cause: unknown): void {
    const storyId = opened?.story_id;
    if (storyId && isAppError(cause) && cause.code === "module.off")
      app.features.invalidate({ kind: "story", id: storyId });
  }

  function notify(request: ToastRequest): void {
    if (alive) undoToast = showToast(request);
  }

  const { write, undoable, forget, ...sceneWrites } = sceneWriter({
    app,
    onfailed: noticeOff,
    notify,
    reload: () => (alive ? load() : Promise.resolve()),
  });

  async function addScene(fields: SceneFields): Promise<string> {
    const { context_id, timeline_id, timeline_name } = current();
    const { scene_id } = await write(["scene", fields], (op_id) =>
      app.tlSceneCreate({
        op_id,
        context_id,
        ...(timeline_id === null ? { timeline_name } : { timeline_id }),
        fields: {
          title: fields.title,
          ...(fields.summary === null ? {} : { summary: fields.summary }),
          ...(fields.type_code === null ? {} : { type_code: fields.type_code }),
        },
        position: { volume_id: null, before_scene_id: null },
      }),
    );
    undoable(t("timeline.toast.scene_added", { name: fields.title }), (op_id) =>
      app.tlSceneArchive({ op_id, context_id, scene_id }),
    );
    await load();
    return scene_id;
  }

  const saveScene = (
    scene_id: string,
    fields: SceneFields,
    before: SceneFields,
  ): Promise<void> =>
    sceneWrites.saveScene(
      { context_id: current().context_id, scene_id },
      fields,
      before,
    );

  const archiveScene = (scene_id: string, name: string): Promise<void> =>
    sceneWrites.archiveScene(
      { context_id: current().context_id, scene_id },
      name,
    );

  // Arc của Truyện cần Timeline trước. Lõi trả Timeline đã có nếu lượt trước đã tạo xong.
  async function ensureTimeline(): Promise<void> {
    const { context_id, timeline_id, timeline_name } = current();
    if (timeline_id !== null) return;
    timelineOp ??= newOpId();
    try {
      const { timeline: created } = await app.tlTimelineCreate({
        op_id: timelineOp,
        context_id,
        name: timeline_name,
      });
      opened = { ...current(), timeline_id: created.timeline_id };
      timelineOp = undefined;
    } catch (cause) {
      noticeOff(cause);
      throw cause;
    }
  }

  async function saveArc(change: ArcChange): Promise<string> {
    await ensureTimeline();
    const { board, context_id } = current();
    const before = board.arcs.find(({ arc_id }) => arc_id === change.arc_id);
    const request = {
      context_id,
      arc_id: change.arc_id,
      title: change.title,
      color: change.color,
      add: [...change.add],
      remove: [...change.remove],
    };
    const { arc_id, added, removed } = await write(
      ["arc", change],
      async (op_id, resent) => {
        const saved = await app.tlArcSave({ op_id, ...request });
        // Lượt gửi lại có thể không còn biết phần đã gỡ; phần gửi đi đều có ở lần đọc trước lúc lưu.
        return resent ? { ...saved, removed: request.remove } : saved;
      },
    );
    const name = shownName(change.title);
    if (before) {
      undoable(t("timeline.toast.arc_saved", { name }), (op_id) =>
        app.tlArcSave({
          op_id,
          context_id,
          arc_id,
          title: before.title,
          color: before.color,
          add: removed,
          remove: added,
        }),
      );
    } else {
      undoable(t("timeline.toast.arc_created", { name }), (op_id) =>
        app.tlArcArchive({ op_id, context_id, arc_id }),
      );
    }
    await load();
    return arc_id;
  }

  async function archiveArc(arc_id: string, name: string): Promise<void> {
    const { context_id } = current();
    await write(["archive", arc_id], (op_id) =>
      app.tlArcArchive({ op_id, context_id, arc_id }),
    );
    undoable(t("timeline.toast.arc_archived", { name }), (op_id) =>
      app.tlArcRestore({ op_id, context_id, arc_id }),
    );
    await load();
  }

  // Mở Chương trong Soạn thảo. Chỗ của cảnh đọc lúc bấm, vì bài có thể vừa đổi từ khi màn này đọc.
  let opening = false;
  async function openInStudio(
    chapter: BoardChapter,
    scene: TlNarrativeScene | null,
    here: TabPlace,
  ): Promise<void> {
    if (!onopendoc || opening) return;
    const { chapter_id } = chapter;
    const { context_id } = current();
    opening = true;
    try {
      let { doc_id } = chapter;
      let placed = false;
      if (scene) {
        const { scenes } = await app.tlChapterScenesGet({
          context_id,
          chapter_id,
        });
        const found = scenes.find((item) => item.scene_id === scene.scene_id);
        doc_id = found?.parts[0]?.doc_id ?? doc_id;
        placed = found?.parts.some(({ place }) => place !== null) ?? false;
      }
      if (!alive || doc_id === null) return;
      onopendoc(
        { context_id, doc_id },
        scene && placed ? { chapter_id, scene_id: scene.scene_id } : null,
        withPlace(params, here),
      );
      // Thông báo này nói về Chương vừa mở, nên không đóng theo màn như Hoàn tác.
      if (scene && !placed)
        showToast({ message: t("timeline.scene.unplaced") });
    } catch (cause) {
      // Chương hay cảnh vừa vào Lưu trữ ở nơi khác: báo rồi đọc lại bảng.
      notify({ message: errorText(cause) });
      await load();
    } finally {
      opening = false;
    }
  }

  // Bỏ hộp sau một lượt lỗi: lõi có thể đã ghi, nên đọc lại.
  function abandon(): void {
    forget();
    void load();
  }
</script>

<div class="back">
  <Button label={t("timeline.back")} onclick={onback} />
</div>
{#if error}
  <div class="error" role="alert">
    <span>{error}</span>
    <Button
      label={t("ui.basic.error_state.retry")}
      onclick={() => void load()}
    />
  </div>
{/if}
{#if opened !== undefined || !error}
  <TimelineTab
    board={opened?.board ?? null}
    {situation}
    readableWhenOff
    {place}
    onopen={onopendoc
      ? (
          chapter: BoardChapter,
          scene: TlNarrativeScene | null,
          here: TabPlace,
        ) => void openInStudio(chapter, scene, here)
      : undefined}
    onaddscene={addScene}
    onsavescene={saveScene}
    onarchivescene={archiveScene}
    onsavearc={saveArc}
    onarchivearc={archiveArc}
    onabandon={abandon}
  />
{/if}

<style>
  .back {
    padding: var(--space-5) var(--space-5) 0;
  }

  .error {
    display: flex;
    align-items: center;
    gap: var(--space-3);
    margin: var(--space-5);
    color: var(--color-text);
    font-family: var(--font-ui);
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
  }
</style>
