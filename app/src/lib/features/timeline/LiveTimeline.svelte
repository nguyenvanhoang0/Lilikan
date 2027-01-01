<!-- Nối tab Timeline với lõi (phiếu P-E19): đọc lại sau mỗi lượt ghi, gửi lại cùng `op_id`, Hoàn tác bằng lệnh ngược. -->
<script module lang="ts">
  import { newOpId } from "../../bridge/commands";
  import { isAppError } from "../../bridge/gen/commands";
  import { t } from "../../i18n/translate";
  import { answered } from "../../workspace/idea-writes";
  import type { OpId } from "../../types/gen/OpId";
  import { errorText, shownName } from "./labels";
  import type {
    SceneKey,
    SceneWriter,
    SceneWriterHost,
    UndoOptions,
  } from "./live";
  import { PendingWrite, type WriteSteps } from "./pending-write";
  import type { SceneFields } from "./timeline";

  // Gửi lượt ghi kèm Hoàn tác, dùng chung với cột Timeline của Soạn thảo (phiếu P-F14).
  export function sceneWriter({
    app,
    onfailed,
    notify,
    reload,
    reveal,
  }: SceneWriterHost): SceneWriter {
    // Lượt ghi của hộp đang mở. Hộp nhắm đích khác là lượt khác, không nối vào lượt cũ.
    let pending:
      { readonly target: string; readonly write: unknown } | undefined;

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
    const overwrite = <C,>(
      target: string,
      content: C,
      run: (op: OpId, content: C) => Promise<unknown>,
    ): Promise<unknown> =>
      write<C, unknown>(target, content, { first: run, amend: run });

    // Lỗi thử lại được thì giữ nút Hoàn tác và gửi lại cùng `op_id`.
    function undoable(
      message: string,
      undo: (op: OpId) => Promise<unknown>,
      { after, say = errorText }: UndoOptions = {},
    ): void {
      const op = newOpId();
      const onundo = () => {
        void answered(undo(op))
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
      notify({ message, onundo });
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
</script>

<script lang="ts">
  import { onMount, tick, untrack } from "svelte";
  import { appCommands } from "../../bridge/app-commands";
  import {
    currentToast,
    dismissToast,
    showToast,
    type ToastRequest,
  } from "../../shell/toast";
  import type { FeatureViewProps } from "../../shell/registry";
  import type { TlArc } from "../../types/gen/TlArc";
  import type { TlArcSaveRes } from "../../types/gen/TlArcSaveRes";
  import type { TlArcTarget } from "../../types/gen/TlArcTarget";
  import type { TlNarrativeScene } from "../../types/gen/TlNarrativeScene";
  import Button from "../../ui/basic/Button.svelte";
  import {
    readPlace,
    readTimeline,
    withPlace,
    type OpenTimeline,
  } from "./live";
  import { SceneMoves } from "./scene-moves.svelte";
  import {
    amendMembers,
    arcsOfMember,
    mergeMembers,
    placeOfScene,
    placeScene,
    samePlace,
    targetKey,
    type ArcChange,
    type BoardChapter,
    type MemberArcs,
    type TabPlace,
  } from "./timeline";
  import type { TlScenePosition } from "../../types/gen/TlScenePosition";
  import type { VolumeId } from "../../types/gen/VolumeId";
  import TimelineTab from "./TimelineTab.svelte";

  interface Props extends FeatureViewProps {
    story: string | null;
    timeline: string | null;
  }

  let { story, timeline, params, onback, onopendoc }: Props = $props();

  const place = untrack(() => readPlace(params));

  const app = appCommands();
  type RevealKind = "scene" | "chapter" | "arc" | "title";
  let tab = $state<{ reveal: (kind: RevealKind, id?: string) => void }>();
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

  // Lỗi đọc giữ bảng cũ trên màn kèm Thử lại; lượt đọc cũ về sau thì bỏ. `done` là thông báo của lượt ghi mà «Thử lại»
  // đang đọc lại cho nó.
  async function load(done?: ToastRequest): Promise<void> {
    const read = ++reads;
    try {
      const next = await readTimeline(app, { story, timeline });
      if (read !== reads) return;
      opened = next;
      error = "";
      settleStale(done);
    } catch (cause) {
      if (read !== reads) return;
      error = errorText(cause);
      if (opened !== undefined) noticeStale(error, done ?? writeToast());
    }
  }

  // Lượt ghi đã xong mà chưa đọc lại được: câu ở đầu trang có thể nằm ngoài khung nhìn, nên nói luôn ở thông báo của lượt
  // ghi, giữ nút Hoàn tác của nó (HD-170).
  let stale:
    | { readonly shown: ToastRequest; readonly done: ToastRequest | undefined }
    | undefined;

  function writeToast(): ToastRequest | undefined {
    const shown = currentToast();
    if (shown === null) return undefined;
    if (shown === stale?.shown) return stale.done;
    return shown === undoToast ? shown : undefined;
  }

  function noticeStale(cause: string, done: ToastRequest | undefined): void {
    if (!alive) return;
    const shown = showToast({
      ...done,
      message: done
        ? t("timeline.toast.reread_after", { done: done.message, cause })
        : t("timeline.toast.reread", { cause }),
      viewLabel: t("ui.basic.error_state.retry"),
      onview: () => void load(done).then(() => focus()),
    });
    undoToast = shown;
    stale = { shown, done };
  }

  // Đọc lại được rồi: trả thông báo của lượt ghi về như cũ, để vẫn còn Hoàn tác.
  function settleStale(done: ToastRequest | undefined): void {
    const shown = stale?.shown;
    const again = done ?? writeToast();
    if (!shown) return;
    stale = undefined;
    if (currentToast() === shown) dismissToast(shown);
    else if (!done) return;
    if (again) notify(again);
  }

  // Mục của lượt ghi gần nhất: Hoàn tác và «Thử lại» trả focus về đó (HD-174).
  let focus: () => void = () => tab?.reveal("title");
  function about(kind: RevealKind, id: string): { after: () => void } {
    focus = () => tab?.reveal(kind, id);
    return { after: focus };
  }

  // Khối báo lỗi, cùng nút vừa bấm, bị gỡ khi đọc xong.
  async function retry(): Promise<void> {
    await load();
    await tick();
    if (!error) tab?.reveal("title");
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

  const { write, overwrite, undoable, forget, ...sceneWrites } = sceneWriter({
    app,
    onfailed: noticeOff,
    notify,
    reload: () => (alive ? load() : Promise.resolve()),
    reveal: (sceneId) => tab?.reveal("scene", sceneId),
  });

  // ---------- xếp lại cảnh dự kiến (phiếu P-F27) ----------

  const moves = new SceneMoves({
    send: ({ scene_id, to }) =>
      app.tlSceneMove({
        op_id: newOpId(),
        context_id: current().context_id,
        scene_id,
        position: to,
      }),
    settle: ({ scene_id, to }) => {
      const now = current();
      // Lượt đọc bắt đầu trước khi lõi nhận lượt này sẽ về với thứ tự cũ.
      reads += 1;
      opened = {
        ...now,
        board: placeScene(now.board, scene_id, to) ?? now.board,
      };
    },
    reread: async () => {
      await load();
      return alive && !error && opened ? opened.board : null;
    },
    onfailed: noticeOff,
    notify,
    reveal: (sceneId) => tab?.reveal("scene", sceneId),
  });
  const board = $derived(opened ? moves.shown(opened.board) : null);

  function placeName(volumeId: VolumeId | null): string {
    return (
      current().board.volumes.find(({ volume_id }) => volume_id === volumeId)
        ?.title ?? t("timeline.unallocated")
    );
  }

  function moveScene(
    scene_id: string,
    sceneName: string,
    to: TlScenePosition,
  ): void {
    const back = board && placeOfScene(board, scene_id);
    if (!back || samePlace(back, to)) return;
    const name = shownName(sceneName);
    about("scene", scene_id);
    moves.add({
      scene_id,
      to,
      back,
      message:
        to.volume_id === back.volume_id
          ? t("timeline.toast.scene_moved", { name })
          : t("timeline.toast.scene_moved_to", {
              name,
              place: placeName(to.volume_id),
            }),
    });
  }

  // Arc mới của hộp «Thuộc Arc…» trong một lần mở. Lõi lấy `op_id` của lượt tạo làm ID, nên mất phản hồi vẫn nhận ra nó
  // ở danh sách đọc lại. `sending` là Arc của lượt chưa xong, `made` là các Arc đã tạo xong.
  let sending: { readonly arc_id: string; readonly title: string } | undefined;
  let made: readonly string[] = [];

  function forgetNewArcs(): void {
    sending = undefined;
    made = [];
  }

  // `title` null là tác giả thôi tạo Arc này.
  async function saveNewArc(
    context_id: OpenTimeline["context_id"],
    target: TlArcTarget,
    title: string | null,
  ): Promise<void> {
    const save = (
      op_id: OpId,
      arc_id: string | null,
      title: string,
    ): Promise<TlArcSaveRes> =>
      app.tlArcSave({
        op_id,
        context_id,
        arc_id,
        title,
        color: null,
        add: [target],
        remove: [],
      });
    const arc_id = await write<string | null, string | null>(
      `member:${targetKey(target)}`,
      title,
      {
        first: async (op_id, title) => {
          if (title === null) return null;
          sending = { arc_id: op_id, title };
          return (await save(op_id, null, title)).arc_id;
        },
        amend: async (op_id, title, { content: from, result: arc_id }) => {
          if (arc_id === null) return null;
          if (title === null) {
            await app.tlArcArchive({ op_id, context_id, arc_id });
            return arc_id;
          }
          sending = { arc_id, title };
          if (from === null)
            await app.tlArcRestore({ op_id, context_id, arc_id });
          await save(from === null ? newOpId() : op_id, arc_id, title);
          return arc_id;
        },
      },
    );
    sending = undefined;
    if (arc_id !== null && title !== null) made = [...made, arc_id];
  }

  // Thêm Arc đã có hay gỡ Arc đã gỡ không phải lỗi, nên gửi lại được sau một lượt dở dang.
  async function saveMemberArcs(
    target: TlArcTarget,
    name: string,
    { wanted, before, title }: MemberArcs,
  ): Promise<void> {
    const { context_id } = current();
    const change = async (
      from: readonly string[],
      to: readonly string[],
      skip: readonly string[],
    ): Promise<void> => {
      const missing = (ids: readonly string[], others: readonly string[]) =>
        ids.filter((id) => !others.includes(id) && !skip.includes(id));
      for (const arc_id of missing(to, from))
        await answered(
          app.tlArcMemberAdd({ op_id: newOpId(), context_id, arc_id, target }),
        );
      for (const arc_id of missing(from, to))
        await answered(
          app.tlArcMemberRemove({
            op_id: newOpId(),
            context_id,
            arc_id,
            target,
          }),
        );
    };
    try {
      const { board } = current();
      const unsure = sending;
      await change(
        arcsOfMember(board, target),
        wanted,
        unsure ? [unsure.arc_id] : [],
      );
      if (title !== null) await ensureTimeline();
      const ticked =
        unsure && wanted.includes(unsure.arc_id)
          ? board.arcs.find(({ arc_id }) => arc_id === unsure.arc_id)
          : undefined;
      // Tác giả đánh dấu chính Arc đó thì giữ nó; tên đang gõ là tên khác thì mới là một Arc nữa.
      const another =
        ticked && title !== ticked.title && title !== unsure?.title;
      if (another) await saveNewArc(context_id, target, ticked.title);
      if (title !== null || (unsure && !ticked))
        await saveNewArc(context_id, target, title);
    } catch (cause) {
      noticeOff(cause);
      // Phần đã ghi phải hiện ở hộp, để lượt sau tính từ đó.
      await load();
      throw cause;
    }
    const undone = made.map((arc_id) => ({ op_id: newOpId(), arc_id }));
    forgetNewArcs();
    let restored = false;
    undoable(
      t(
        "scene" in target
          ? "timeline.toast.scene_arcs"
          : "timeline.toast.chapter_arcs",
        { name },
      ),
      async () => {
        await change(
          wanted,
          before,
          undone.map(({ arc_id }) => arc_id),
        );
        if (!restored)
          for (const { op_id, arc_id } of undone)
            await app.tlArcArchive({ op_id, context_id, arc_id });
        restored = true;
      },
      about("scene" in target ? "scene" : "chapter", targetKey(target)),
    );
    await load();
  }

  async function addScene(
    fields: SceneFields,
    volume_id: VolumeId | null,
  ): Promise<string> {
    const { context_id, timeline_id, timeline_name, story_id } = current();
    const { scene_id } = await write(
      "scene:new",
      { fields, volume_id },
      {
        first: (op_id, { fields: { title, summary, type_code }, volume_id }) =>
          app.tlSceneCreate({
            op_id,
            context_id,
            ...(timeline_id === null ? { timeline_name } : { timeline_id }),
            fields: {
              title,
              ...(summary === null ? {} : { summary }),
              ...(type_code === null ? {} : { type_code }),
            },
            position: { volume_id, before_scene_id: null },
          }),
        // Đặt lại tên và nơi đều gửi lại được mà không đổi gì thêm.
        amend: async (op_id, to, { content: from, result }) => {
          const { scene_id } = result;
          await app.tlSceneUpdate({
            op_id,
            context_id,
            scene_id,
            ...to.fields,
          });
          if (to.volume_id !== from.volume_id)
            await app.tlSceneMove({
              op_id: newOpId(),
              context_id,
              scene_id,
              position: { volume_id: to.volume_id, before_scene_id: null },
            });
          return result;
        },
      },
    );
    undoable(
      story_id === null
        ? t("timeline.toast.scene_added_here", { name: fields.title })
        : t("timeline.toast.scene_added", {
            name: fields.title,
            place: placeName(volume_id),
          }),
      (op_id) => app.tlSceneArchive({ op_id, context_id, scene_id }),
      about("scene", scene_id),
    );
    await load();
    return scene_id;
  }

  const saveScene = (
    scene_id: string,
    fields: SceneFields,
    before: SceneFields,
  ): Promise<void> => {
    about("scene", scene_id);
    return sceneWrites.saveScene(
      { context_id: current().context_id, scene_id },
      fields,
      before,
    );
  };

  const archiveScene = (scene_id: string, name: string): Promise<void> => {
    about("scene", scene_id);
    return sceneWrites.archiveScene(
      { context_id: current().context_id, scene_id },
      name,
    );
  };

  // Arc của Truyện cần Timeline trước. Lõi trả Timeline đã có nếu lượt trước đã tạo xong.
  async function ensureTimeline(): Promise<void> {
    const { context_id, timeline_id, timeline_name } = current();
    if (timeline_id !== null) return;
    timelineOp ??= newOpId();
    try {
      const { timeline: created } = await answered(
        app.tlTimelineCreate({
          op_id: timelineOp,
          context_id,
          name: timeline_name,
        }),
      );
      opened = { ...current(), timeline_id: created.timeline_id };
      timelineOp = undefined;
    } catch (cause) {
      noticeOff(cause);
      throw cause;
    }
  }

  async function saveArc(
    change: ArcChange,
    before: TlArc | null,
  ): Promise<string> {
    await ensureTimeline();
    const { context_id } = current();
    // Phần thật sự đổi của một lượt. Lượt gửi lại có thể không còn biết phần đã gỡ; phần gửi đi đều có ở lần đọc trước lúc lưu.
    const send = async (
      op_id: OpId,
      request: ArcChange,
      resent: boolean,
    ): Promise<TlArcSaveRes> => {
      const saved = await app.tlArcSave({
        op_id,
        context_id,
        ...request,
        add: [...request.add],
        remove: [...request.remove],
      });
      return resent ? { ...saved, removed: [...request.remove] } : saved;
    };
    const { arc_id, added, removed } = await write(
      `arc:${change.arc_id ?? "new"}`,
      change,
      {
        first: send,
        amend: async (op_id, to, { content: from, result }, resent) => {
          const { arc_id } = result;
          const next = await send(
            op_id,
            { ...to, arc_id, ...amendMembers(from, to) },
            resent,
          );
          return { arc_id, ...mergeMembers(result, next) };
        },
      },
    );
    const name = shownName(change.title);
    if (before) {
      undoable(
        t("timeline.toast.arc_saved", { name }),
        (op_id) =>
          app.tlArcSave({
            op_id,
            context_id,
            arc_id,
            title: before.title,
            color: before.color,
            add: removed,
            remove: added,
          }),
        about("arc", arc_id),
      );
    } else {
      undoable(
        t("timeline.toast.arc_created", { name }),
        (op_id) => app.tlArcArchive({ op_id, context_id, arc_id }),
        about("arc", arc_id),
      );
    }
    await load();
    return arc_id;
  }

  async function archiveArc(arc_id: string, name: string): Promise<void> {
    const { context_id } = current();
    await overwrite(`archive:${arc_id}`, null, (op_id) =>
      app.tlArcArchive({ op_id, context_id, arc_id }),
    );
    undoable(
      t("timeline.toast.arc_archived", { name }),
      (op_id) => app.tlArcRestore({ op_id, context_id, arc_id }),
      about("arc", arc_id),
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
    forgetNewArcs();
    void load();
  }
</script>

<div class="back">
  <Button label={t("timeline.back")} onclick={onback} />
</div>
{#snippet readError()}
  <div class="error" class:inset={opened !== undefined} role="alert">
    <span>{error}</span>
    <Button
      label={t("ui.basic.error_state.retry")}
      onclick={() => void retry()}
    />
  </div>
{/snippet}
{#if error && opened !== undefined}{@render readError()}{/if}
<TimelineTab
  bind:this={tab}
  {board}
  {situation}
  readError={error ? readError : undefined}
  readableWhenOff
  {place}
  onopen={onopendoc
    ? (chapter: BoardChapter, scene: TlNarrativeScene | null, here: TabPlace) =>
        void openInStudio(chapter, scene, here)
    : undefined}
  onaddscene={addScene}
  onsavescene={saveScene}
  onarchivescene={archiveScene}
  onmovescene={moveScene}
  onmemberarcs={saveMemberArcs}
  onsavearc={saveArc}
  onarchivearc={archiveArc}
  onabandon={abandon}
/>

<style>
  .back {
    padding: var(--space-5) var(--space-5) 0;
  }

  .error {
    display: flex;
    align-items: center;
    gap: var(--space-3);
    color: var(--color-text);
    font-family: var(--font-ui);
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
  }

  /* Bảng cũ còn trên màn: dải đứng trên bảng, thẳng lề với nó. */
  .error.inset {
    margin: var(--space-5);
  }
</style>
