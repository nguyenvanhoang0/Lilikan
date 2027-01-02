<!-- Cột Timeline của Soạn thảo trên kho thật (phiếu P-B48): cảnh của Chương ở khung có focus gần nhất. Trạng thái
     chung nằm ở `SceneBook`, vì cửa sổ lớn của ray dựng bản thứ hai của cột này. Sửa và xóa cảnh dùng hộp và phần gửi
     của tab Timeline (phiếu P-F14, ngoại lệ RG-06 của TL 30/12). -->
<script lang="ts">
  import { onMount, tick, untrack } from "svelte";
  import { appCommands } from "../../bridge/app-commands";
  import { newOpId } from "../../bridge/commands";
  import { t } from "../../i18n/translate";
  import type { FeatureViewProps } from "../../shell/registry";
  import { showToast } from "../../shell/toast";
  import type { Chapter } from "../../types/gen/Chapter";
  import type { ChapterId } from "../../types/gen/ChapterId";
  import type { DocTarget } from "../../types/gen/DocTarget";
  import type { OpId } from "../../types/gen/OpId";
  import type { TlScenePartSplitRes } from "../../types/gen/TlScenePartSplitRes";
  import { ERROR_CODE } from "../../types/gen/codes";
  import ErrorState from "../../ui/basic/ErrorState.svelte";
  import LoadingState from "../../ui/basic/LoadingState.svelte";
  import { canResend, toAppError } from "../../workspace/autosave";
  import { studioContext } from "../../workspace/studio-context";
  import ArchiveDialog from "../timeline/ArchiveDialog.svelte";
  import {
    errorText as writeError,
    moveError,
    shownName,
  } from "../timeline/labels";
  import { sceneWriter, type SceneFields } from "../../workspace/scene-writer";
  import SceneDialog from "../timeline/SceneDialog.svelte";
  import { toolHost } from "../tool-rail/context";
  import {
    chapterItem,
    errorText,
    send,
    storyTimelineName,
    toastSceneMade,
  } from "./live";
  import { chapterLabel, sceneTypes } from "./labels";
  import { sceneBook, type SceneScope } from "./scene-book.svelte";
  import ScenePanel from "./ScenePanel.svelte";
  import {
    neighbourChapter,
    sceneGaps,
    sceneItems,
    scenesOfChapter,
    type SceneGap,
    type SceneItem,
    type WritingPlace,
  } from "./scenes";

  // eslint-disable-next-line no-empty-pattern -- Cột không dùng tham số của tuyến.
  let {}: FeatureViewProps = $props();

  const app = appCommands();
  const studio = studioContext();
  const book = sceneBook();
  const tools = toolHost();
  onMount(() => book.mountColumn());
  // Bọc cả cột để có chỗ nhận focus khi nút vừa bấm bị gỡ.
  let root = $state<HTMLElement>();

  const home = $derived(studio.homeOf(studio.target));
  const docId = $derived(studio.target.doc_id);
  const context = $derived(studio.target.context_id);
  const own = $derived(home.place?.kind === "chapter" ? home.place : null);
  const list = $derived(home.chapters ?? []);
  const viewedId = $derived(
    own && book.stepped?.from === docId
      ? book.stepped.chapterId
      : own?.chapter_id,
  );
  const viewed = $derived(
    list.find(({ chapter_id }) => chapter_id === viewedId),
  );
  // Chương của khung không có trong danh sách khi danh sách chưa kịp đọc lại: vẫn hiện được theo chỗ của Doc.
  const chapter = $derived.by(
    (): Pick<
      Chapter,
      "chapter_id" | "chapter_no" | "title" | "volume_id" | "doc_id"
    > | null => {
      if (viewed) return viewed;
      return own && home.chapters !== null
        ? { ...own, chapter_no: null, doc_id: docId }
        : null;
    },
  );

  // Nơi của cột: khóa dạng chuỗi để lượt đọc chỉ chạy lại khi Chương hoặc Quyển đổi thật.
  const scopeKey = $derived.by(() => {
    if (chapter)
      return JSON.stringify([context, chapter.chapter_id, chapter.volume_id]);
    return home.place?.kind === "draft" &&
      home.place.story_id !== null &&
      home.chaptersError === null &&
      home.chapters?.length === 0
      ? JSON.stringify([context, null, home.place.volume_id])
      : null;
  });
  const scope = $derived.by((): SceneScope | null => {
    if (scopeKey === null) return null;
    const [context_id, chapter_id, volume_id] = JSON.parse(scopeKey) as [
      SceneScope["context_id"],
      SceneScope["chapter_id"],
      SceneScope["volume_id"],
    ];
    return { context_id, chapter_id, volume_id };
  });

  $effect(() => {
    const watched = scope;
    if (watched) return untrack(() => book.watch(watched));
  });

  // Không đọc được danh sách thì không biết Truyện của bản thảo đã có Chương chưa. Cột của một Chương không cần danh
  // sách đó nên vẫn dùng được (phiếu P-E70).
  const homeError = $derived(
    home.error ??
      (home.place?.kind === "draft" && home.place.story_id !== null
        ? home.chaptersError
        : null),
  );

  const read = $derived(scope ? book.read(scope) : undefined);
  // Lần đọc sau cùng lỗi: không giữ danh sách cũ khi Chương đã vào Lưu trữ.
  const archived = $derived(
    [read?.error, home.error].some((error) =>
      error?.code.startsWith("notfound."),
    ),
  );

  const viewedDoc = $derived(chapter?.doc_id ?? null);
  let textError = $state.raw<unknown>(null);
  function readText(target: DocTarget): void {
    textError = null;
    void book.readParagraphs(target).catch((reason: unknown) => {
      textError = reason;
    });
  }
  // Chương chưa mở trên khung nào: đọc bài để tính số đoạn và dải chưa gắn cảnh.
  const known = $derived(Boolean(read?.res));
  $effect(() => {
    const doc_id = viewedDoc;
    if (doc_id === null || !known || book.isOpen(doc_id)) return;
    const target = { context_id: context, doc_id };
    untrack(() => {
      readText(target);
    });
  });

  const paragraphs = $derived(
    viewedDoc === null ? undefined : book.paragraphs(viewedDoc),
  );
  // Chương chưa có cảnh gắn đoạn thì không phải chờ bài.
  const needsText = $derived(
    viewedDoc !== null &&
      Boolean(
        (read?.res?.scenes.length ?? 0) + (read?.res?.continued.length ?? 0),
      ),
  );
  const scenes = $derived(
    read?.res && (paragraphs || !needsText)
      ? sceneItems(read.res, chapter?.chapter_id ?? null, paragraphs?.ids ?? [])
      : null,
  );
  const unallocated = $derived(
    read?.res
      ? sceneItems(
          {
            ...read.res,
            scenes: [],
            continued: [],
            planned: [...read.res.unallocated],
          },
          chapter?.chapter_id ?? null,
          [],
        )
      : [],
  );
  const gaps = $derived(
    scenes && paragraphs && chapter ? sceneGaps(scenes, paragraphs) : [],
  );

  const place = $derived.by((): WritingPlace | null => {
    if (chapter) return { kind: "chapter", chapter: chapterItem(chapter) };
    if (home.place?.kind !== "draft") return null;
    if (home.place.story_id === null) return { kind: "draft" };
    return scope ? { kind: "no_chapter" } : null;
  });
  const situation = $derived(
    place?.kind === "draft"
      ? "normal"
      : !scenes
        ? "loading"
        : !read?.res?.enabled
          ? "off"
          : app.readOnly()
            ? "read_only"
            : "normal",
  );
  const plannedLabel = $derived(
    chapter === null
      ? undefined
      : chapter.volume_id === null
        ? t("scene_forms.panel.unallocated")
        : t("scene_forms.panel.planned_of", {
            volume:
              home.volumes.find(
                ({ volume_id }) => volume_id === chapter.volume_id,
              )?.title || t("library.story.volume_untitled"),
          }),
  );

  // Chương của khung viết khi cột đang xem Chương khác.
  const frameChapter = $derived.by(() => {
    if (!own || own.chapter_id === chapter?.chapter_id) return null;
    const listed = list.find(({ chapter_id }) => chapter_id === own.chapter_id);
    return chapterItem(listed ?? { ...own, chapter_no: null });
  });

  function back(): void {
    book.picked = null;
    book.stepped = null;
    root?.focus();
  }

  // Bấm «Thử lại» thì khối báo lỗi, cùng nút vừa bấm, bị gỡ khi đọc xong: đưa focus về đầu bảng.
  let retried = false;
  const failing = $derived(
    Boolean(homeError ?? read?.error) || (textError !== null && !paragraphs),
  );
  function retry(run: () => void): void {
    retried = true;
    run();
  }
  $effect(() => {
    if (failing || !retried) return;
    retried = false;
    void tick().then(() => {
      if (root?.ownerDocument.activeElement === root?.ownerDocument.body)
        root?.focus();
    });
  });

  // Thứ làm cột không có danh sách cảnh. Chương đang xem đã biết thì đầu cột và lối về vẫn còn (phiếu P-F79).
  const problem = $derived.by(
    (): "gone" | { error: unknown; again: () => void } | null => {
      if (archived) return "gone";
      if (homeError) {
        const target = studio.target;
        return {
          error: homeError,
          again: () => {
            studio.retryHome(target);
          },
        };
      }
      if (scope && read?.error) {
        const failed = scope;
        return { error: read.error, again: () => void book.load(failed) };
      }
      if (textError === null || !needsText || viewedDoc === null || paragraphs)
        return null;
      const target = { context_id: context, doc_id: viewedDoc };
      return {
        error: textError,
        again: () => {
          readText(target);
        },
      };
    },
  );
  const goneText = $derived(
    [read?.error, home.error].some(
      (error) => error?.code === ERROR_CODE["notfound.archived"],
    )
      ? t("scene_forms.panel.archived")
      : t("scene_forms.panel.gone"),
  );
  const failedText = (error: unknown): string | undefined =>
    chapter
      ? t("scene_forms.panel.read_failed", {
          chapter: chapterLabel(chapterItem(chapter)),
          reason: errorText(toAppError(error)),
        })
      : undefined;

  const neighbour = (step: -1 | 1) =>
    chapter
      ? neighbourChapter(list.map(chapterItem), chapter.chapter_id, step)
      : undefined;

  function step(by: -1 | 1): void {
    const next = neighbour(by);
    if (!next) return;
    book.picked = null;
    book.stepped = { from: docId, chapterId: next.chapter_id as ChapterId };
  }

  function pick(key: string | null): void {
    if (!chapter) return;
    const { chapter_id, doc_id } = chapter;
    book.pick(chapter_id, key);
    if (key === null || doc_id === null) return;
    const target = { context_id: context, doc_id };
    const show = () => studio.show(target);
    // Chương có thể đang mở ở tab khác: cột đi theo để vẫn còn chỗ bỏ tô.
    const row = CSS.escape(key);
    if (tools)
      tools.leaveWindow(
        () => void tools.carry(show),
        `[data-scene="${row}"], [data-scene-gap="${row}"] [aria-pressed]`,
      );
    else void show();
  }

  // ---------- tạo, sửa, xóa cảnh từ cột (phiếu P-F14) ----------

  const creator = $derived(
    viewedDoc !== null && studio.writing?.target.doc_id === viewedDoc
      ? book.creator(viewedDoc)
      : undefined,
  );
  const createFrom = $derived.by(() => {
    const open = creator;
    if (!open) return undefined;
    return ({ passage }: SceneGap, from: HTMLElement) => {
      const run = () => {
        open(passage, from);
      };
      if (tools) tools.leaveWindow(run);
      else run();
    };
  });

  const writer = sceneWriter({
    app,
    notify: showToast,
    reload: () => {
      const target = scope;
      return target ? book.load(target) : Promise.resolve();
    },
  });
  // Cảnh và nơi của nó lúc mở hộp: cột có thể đã theo khung khác khi lượt ghi về.
  let edited = $state.raw<{
    readonly scene: SceneFields;
    readonly scene_id: string;
    readonly context_id: SceneScope["context_id"];
    // Cảnh đã có bản văn, kể cả khi mất chỗ trong bài.
    readonly written: boolean;
  } | null>(null);
  let editOpen = $state(false);
  let archiveOpen = $state(false);
  let writing = $state(false);
  let failure = $state("");
  let dialogRun = $state(0);

  function choose({ scene_id, title, summary, type_code }: SceneItem): void {
    const res = read?.res;
    const written = [...(res?.scenes ?? []), ...(res?.continued ?? [])].some(
      (s) => s.scene_id === scene_id,
    );
    edited = {
      scene: { title, summary: summary ?? null, type_code },
      scene_id,
      context_id: context,
      written,
    };
    failure = "";
    dialogRun += 1;
  }

  async function submit(run: () => Promise<void>): Promise<boolean> {
    if (writing) return false;
    writing = true;
    failure = "";
    try {
      await run();
      return true;
    } catch (cause) {
      failure = writeError(cause);
      return false;
    } finally {
      writing = false;
    }
  }

  // Bỏ hộp sau một lượt lỗi: lõi có thể đã ghi, nên đọc lại.
  $effect(() => {
    if (editOpen || archiveOpen || !failure) return;
    failure = "";
    writer.forget();
    if (scope) void book.load(scope);
  });

  async function saveEdited(fields: SceneFields): Promise<void> {
    const target = edited;
    if (!target) return;
    const { scene, scene_id, context_id } = target;
    // Lượt trước lỗi thì lõi có thể đã ghi tên khác: vẫn gửi.
    const same =
      !failure &&
      fields.title === scene.title &&
      fields.summary === scene.summary &&
      fields.type_code === scene.type_code;
    if (
      same ||
      (await submit(() =>
        writer.saveScene({ context_id, scene_id }, fields, scene),
      ))
    )
      editOpen = false;
  }

  async function archiveEdited(): Promise<void> {
    const target = edited;
    if (!target) return;
    const { scene, scene_id, context_id } = target;
    const done = await submit(() =>
      writer.archiveScene({ context_id, scene_id }, shownName(scene.title)),
    );
    if (!done) return;
    if (book.picked?.key === scene_id) book.picked = null;
    archiveOpen = false;
    // Hàng của cảnh đã đi cùng nút ⋯ vừa mở hộp.
    await tick();
    root?.focus();
  }

  // Đưa cảnh «Chưa phân bổ» vào cuối Quyển đang xem (phiếu P-F27). Lõi không nhận ra lượt dời gửi lại, nên lỗi hay chưa
  // rõ kết quả đều đọc lại rồi báo một câu.
  let adopting = false;
  async function adopt({ scene_id, title }: SceneItem): Promise<void> {
    const target = scope;
    if (!target || target.volume_id === null || adopting) return;
    const { context_id, volume_id } = target;
    const loose = read?.res?.unallocated ?? [];
    const next = loose[loose.findIndex((s) => s.scene_id === scene_id) + 1];
    const move = async (
      op_id: OpId,
      to: typeof volume_id | null,
      before_scene_id: string | null,
    ): Promise<void> => {
      await send(
        app.tlSceneMove({
          op_id,
          context_id,
          scene_id,
          position: { volume_id: to, before_scene_id },
        }),
      );
    };
    adopting = true;
    try {
      await move(newOpId(), volume_id, null);
      writer.undoable(
        t("timeline.toast.scene_moved_to", {
          name: shownName(title),
          place:
            home.volumes.find((volume) => volume.volume_id === volume_id)
              ?.title || t("library.story.volume_untitled"),
        }),
        (op_id) => move(op_id, null, next?.scene_id ?? null),
        {
          after: () => {
            if (mayTakeFocus()) root?.focus();
          },
          say: moveError,
        },
      );
    } catch (cause) {
      showToast({ message: moveError(cause) });
    } finally {
      adopting = false;
    }
    await book.load(target);
    // Hàng của cảnh đã sang nhóm khác cùng nút ⋯ vừa bấm.
    await tick();
    if (!mayTakeFocus()) return;
    const row = root?.querySelector(`[data-scene="${CSS.escape(scene_id)}"]`);
    (
      row
        ?.closest("li")
        ?.querySelector<HTMLElement>('button[aria-haspopup="menu"]') ?? root
    )?.focus();
  }

  // Tách phần ở Chương này của cảnh «tiếp từ» thành cảnh riêng rồi mở ô tên của nó (phiếu P-K46).
  let splitting = false;
  async function splitOff({ scene_id, title }: SceneItem): Promise<void> {
    const target = scope;
    const at = chapter;
    if (!target || !at || splitting) return;
    const { context_id } = target;
    const { chapter_id } = at;
    const run = (op_id: OpId) =>
      app.tlScenePartSplit({ op_id, context_id, scene_id, chapter_id });
    splitting = true;
    try {
      const made = await writer.write<null, TlScenePartSplitRes>(
        `split:${scene_id}:${chapter_id}`,
        null,
        {
          first: run,
          amend: run,
        },
      );
      renaming = Promise.resolve();
      writer.undoable(
        t("timeline.toast.scene_split", {
          name: shownName(title),
          chapter: chapterLabel(chapterItem(at)),
        }),
        async (op_id) => {
          await renaming;
          return app.tlScenePartSplitUndo({
            op_id,
            target_op_id: made.scene_id as OpId,
          });
        },
        {
          after: () => {
            if (mayTakeFocus()) root?.focus();
          },
        },
      );
      if (book.picked?.key === scene_id) book.picked = null;
      await book.load(target);
      if (mayTakeFocus()) naming = made.scene_id;
    } catch (cause) {
      showToast({ message: writeError(cause) });
      await book.load(target);
    } finally {
      splitting = false;
    }
  }

  // Lượt thêm cảnh dự kiến chưa có kết quả: bấm lại thì gửi lại cùng `op_id` (MHT-06).
  let unsure: { key: string; title: string; op_id: OpId } | null = null;
  let adding = $state(false);
  // Cảnh vừa thêm, đang mở ô tên.
  let naming = $state<string | null>(null);
  // Hoàn tác phải tới lõi sau lượt đổi tên, nếu không cảnh vừa bỏ còn bị ghi thêm.
  let renaming: Promise<unknown> = Promise.resolve();

  async function rename(op_id: OpId, title: string): Promise<void> {
    const scene = scenes?.find(({ scene_id }) => scene_id === naming);
    // Để trống thì giữ tên tạm.
    if (!scene || !scope || title.trim() === "") return;
    const { scene_id, summary = null, type_code } = scene;
    const target = scope;
    const { context_id } = target;
    const run = send(
      app.tlSceneUpdate({
        op_id,
        context_id,
        scene_id,
        title: title.trim(),
        summary,
        type_code,
      }),
    );
    renaming = run.catch(() => undefined);
    await run;
    await book.load(target);
  }

  // Tác giả đã quay lại viết trong lúc chờ thì không kéo focus về cột.
  function mayTakeFocus(): boolean {
    const active = root?.ownerDocument.activeElement;
    return (
      active === root?.ownerDocument.body ||
      root?.contains(active ?? null) === true
    );
  }

  async function addPlan(title: string): Promise<void> {
    const target = scope;
    const key = scopeKey;
    if (!target || key === null || adding) return;
    adding = true;
    const attempt =
      unsure?.key === key ? unsure : { key, title, op_id: newOpId() };
    unsure = attempt;
    try {
      const { scene_id } = await send(
        app.tlSceneCreate({
          op_id: attempt.op_id,
          context_id: target.context_id,
          timeline_name: storyTimelineName(home.place?.story_title ?? null),
          fields: { title: attempt.title },
          position: { volume_id: target.volume_id, before_scene_id: null },
        }),
      );
      unsure = null;
      renaming = Promise.resolve();
      toastSceneMade(
        {
          tlSceneArchive: async (req) => {
            await renaming;
            return app.tlSceneArchive(req);
          },
        },
        { context_id: target.context_id, scene_id },
        t("scene_forms.toast.planned"),
        t("scene_forms.toast.planned_undone"),
        () => void book.load(target),
      );
      await book.load(target);
      if (mayTakeFocus()) naming = scene_id;
    } catch (reason) {
      const error = toAppError(reason);
      if (!canResend(error)) unsure = null;
      showToast({ message: errorText(error) });
      void book.load(target);
    } finally {
      adding = false;
    }
  }

  // Lượt xin từ Bảng lệnh (phiếu P-F70): như bấm nút, và mở ô tên vì tác giả vừa gọi lệnh. Không thêm được thì cột
  // tự nói lý do.
  $effect(() => {
    if (!book.planAsked) return;
    if (failing) book.planAsked = false;
    if (place === null || situation === "loading") return;
    book.planAsked = false;
    if (situation !== "normal" || place.kind === "draft") return;
    untrack(() => {
      const planned = scenesOfChapter(
        scenes ?? [],
        chapter?.chapter_id ?? null,
      ).filter((scene) => scene.passage === null).length;
      root?.focus();
      void addPlan(t("scene_forms.panel.plan_name", { number: planned + 1 }));
    });
  });
</script>

{#snippet trouble()}
  {#if problem === "gone"}
    <p class="message" role="status">{goneText}</p>
  {:else if problem}
    <ErrorState
      error={problem.error}
      message={failedText(problem.error)}
      onretry={() => {
        retry(problem.again);
      }}
    />
  {/if}
{/snippet}

<div
  class="column"
  bind:this={root}
  role="group"
  aria-label={t("scene_forms.panel.title")}
  tabindex="-1"
  data-scene-column
>
  {#if place && (!problem || chapter)}
    <ScenePanel
      {place}
      problem={problem ? trouble : undefined}
      showNotice={false}
      scenes={scenes ?? []}
      {situation}
      picked={book.picked?.key ?? null}
      {gaps}
      paragraphCount={paragraphs?.ids.length}
      {frameChapter}
      onback={back}
      hasPrevious={neighbour(-1) !== undefined}
      hasNext={neighbour(1) !== undefined}
      {plannedLabel}
      {unallocated}
      onadopt={(scene: SceneItem) => void adopt(scene)}
      busy={adding}
      onstep={step}
      onpick={pick}
      onaddplan={(title: string) => void addPlan(title)}
      onedit={(scene: SceneItem) => {
        choose(scene);
        editOpen = true;
      }}
      onarchive={(scene: SceneItem) => {
        choose(scene);
        archiveOpen = true;
      }}
      onsplit={(scene: SceneItem) => void splitOff(scene)}
      oncreate={createFrom}
      {naming}
      onrename={rename}
      onnamed={() => (naming = null)}
    />
  {:else if problem}
    {@render trouble()}
  {:else if home.place && home.chapters !== null}
    <p class="message">{t("scene_forms.panel.draft_in_story")}</p>
  {:else}
    <LoadingState />
  {/if}
</div>

{#key dialogRun}
  {#if edited}
    <SceneDialog
      bind:open={editOpen}
      scene={edited.scene}
      types={sceneTypes(read?.res?.scene_types)}
      busy={writing}
      error={failure}
      onsave={(fields: SceneFields) => void saveEdited(fields)}
    />
    <ArchiveDialog
      bind:open={archiveOpen}
      title={t("timeline.archive.scene_title", {
        name: shownName(edited.scene.title),
      })}
      lead={t(
        edited.written
          ? "timeline.archive.scene_lead_written"
          : "timeline.archive.scene_lead",
      )}
      confirm={t("timeline.archive.scene_confirm")}
      busy={writing}
      error={failure}
      onconfirm={() => void archiveEdited()}
    />
  {/if}
{/key}

<style>
  .column {
    block-size: 100%;
  }

  .column:focus-visible {
    outline: var(--focus-ring-width) solid var(--color-focus);
    outline-offset: var(--border-width);
  }

  .message {
    margin: 0;
    color: var(--color-text-muted);
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
  }
</style>
