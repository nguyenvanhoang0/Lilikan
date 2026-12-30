<!-- Cột Timeline của Soạn thảo trên kho thật (phiếu P-B48): cảnh của Chương ở khung có focus gần nhất. Trạng thái
     chung nằm ở `SceneBook`, vì cửa sổ lớn của ray dựng bản thứ hai của cột này. -->
<script lang="ts">
  import { onMount, untrack } from "svelte";
  import { appCommands } from "../../bridge/app-commands";
  import { newOpId } from "../../bridge/commands";
  import { t } from "../../i18n/translate";
  import type { FeatureViewProps } from "../../shell/registry";
  import { showToast } from "../../shell/toast";
  import type { Chapter } from "../../types/gen/Chapter";
  import type { ChapterId } from "../../types/gen/ChapterId";
  import type { DocTarget } from "../../types/gen/DocTarget";
  import type { OpId } from "../../types/gen/OpId";
  import ErrorState from "../../ui/basic/ErrorState.svelte";
  import LoadingState from "../../ui/basic/LoadingState.svelte";
  import { canResend, toAppError } from "../../workspace/autosave";
  import { studioContext } from "../../workspace/studio-context";
  import { toolHost } from "../tool-rail/context";
  import {
    chapterItem,
    errorText,
    send,
    storyTimelineName,
    toastSceneMade,
  } from "./live";
  import { sceneBook, type SceneScope } from "./scene-book.svelte";
  import ScenePanel from "./ScenePanel.svelte";
  import {
    neighbourChapter,
    sceneItems,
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
  // Chương chưa mở trên khung nào: đọc bài để tính số đoạn. Chỉ cần khi có cảnh gắn đoạn.
  $effect(() => {
    const doc_id = viewedDoc;
    if (doc_id === null || !read?.res?.scenes.length || book.isOpen(doc_id))
      return;
    const target = { context_id: context, doc_id };
    untrack(() => {
      readText(target);
    });
  });

  const paragraphs = $derived(
    viewedDoc === null || !read?.res?.scenes.length
      ? []
      : book.paragraphs(viewedDoc),
  );
  const scenes = $derived(
    read?.res && paragraphs
      ? sceneItems(read.res, chapter?.chapter_id ?? null, paragraphs)
      : null,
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

  function pick(scene: SceneItem | null): void {
    if (!chapter) return;
    const { chapter_id, doc_id } = chapter;
    book.pick(chapter_id, scene?.scene_id ?? null);
    if (scene === null || doc_id === null) return;
    const target = { context_id: context, doc_id };
    const show = () => void studio.show(target);
    if (tools) tools.leaveWindow(show);
    else show();
  }

  // Lượt thêm cảnh dự kiến chưa có kết quả: bấm lại thì gửi lại cùng `op_id` (MHT-06).
  let unsure: { key: string; title: string; op_id: OpId } | null = null;
  let adding = $state(false);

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
      toastSceneMade(
        app,
        { context_id: target.context_id, scene_id },
        t("scene_forms.toast.planned"),
        t("scene_forms.toast.planned_undone"),
        () => void book.load(target),
      );
    } catch (reason) {
      const error = toAppError(reason);
      if (!canResend(error)) unsure = null;
      showToast({ message: errorText(error) });
    } finally {
      adding = false;
      void book.load(target);
    }
  }
</script>

{#if archived}
  <p class="message" role="status">{t("scene_forms.panel.archived")}</p>
{:else if homeError}
  <ErrorState
    error={homeError}
    onretry={() => {
      studio.retryHome(studio.target);
    }}
  />
{:else if scope && read?.error}
  {@const failed = scope}
  <ErrorState error={read.error} onretry={() => void book.load(failed)} />
{:else if textError !== null && viewedDoc !== null && !paragraphs}
  {@const target = { context_id: context, doc_id: viewedDoc }}
  <ErrorState
    error={textError}
    onretry={() => {
      readText(target);
    }}
  />
{:else if place}
  <ScenePanel
    {place}
    scenes={scenes ?? []}
    {situation}
    picked={book.picked?.sceneId ?? null}
    hasPrevious={neighbour(-1) !== undefined}
    hasNext={neighbour(1) !== undefined}
    {plannedLabel}
    busy={adding}
    onstep={step}
    onpick={pick}
    onaddplan={(title: string) => void addPlan(title)}
  />
{:else if home.place && home.chapters !== null}
  <p class="message">{t("scene_forms.panel.draft_in_story")}</p>
{:else}
  <LoadingState />
{/if}

<style>
  .message {
    margin: 0;
    padding: var(--space-3);
    color: var(--color-text-muted);
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
  }
</style>
