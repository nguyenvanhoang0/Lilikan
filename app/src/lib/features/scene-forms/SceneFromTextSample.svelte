<!--
  Vùng viết mẫu ghép thanh nổi chung của trình soạn với cột Timeline (phiếu P-B71, P-F75; A25 mục 2), xem ở
  `#/p/scene-from-text`.
  `?doc=draft` là bản thảo độc lập; `?width=` đổi bề rộng cột trong khoảng 240–420 px của P-B64.
-->
<script lang="ts">
  import { tick } from "svelte";
  import DocEditor from "../../editor/DocEditor.svelte";
  import type { SelectionCommand } from "../../editor/selection";
  import SelectionLayer from "../../editor/SelectionLayer.svelte";
  import type {
    DocContent,
    DocEditor as DocEditorApi,
  } from "../../editor/create-editor";
  import { t } from "../../i18n/translate";
  import type { FeatureViewProps } from "../../shell/registry";
  import { showToast } from "../../shell/toast";
  import { viewState } from "../../shell/view-state";
  import ViewStateNotice from "../../shell/ViewStateNotice.svelte";
  import LoadingState from "../../ui/basic/LoadingState.svelte";
  import CreateSceneDialog from "./CreateSceneDialog.svelte";
  import { toastUndo } from "./labels";
  import {
    addPassageHighlight,
    highlightPassages,
    readSelection,
    type TextSelectionInfo,
  } from "./passage-editor";
  import {
    OPEN_CHAPTER,
    SAMPLE_CHAPTERS,
    SAMPLE_DRAFT_TITLE,
    samplePlace,
    sampleStore,
    STORY_TITLE,
    VOLUME_TITLE,
  } from "./sample";
  import ScenePanel from "./ScenePanel.svelte";
  import {
    canWrite,
    neighbourChapter,
    placedParts,
    sceneName,
    type SceneItem,
  } from "./scenes";

  let { params }: FeatureViewProps = $props();

  const PANEL_WIDTH = { min: 240, max: 420, start: 280 };

  const situation = $derived(viewState(params));
  const store = $derived(sampleStore(situation));
  let chapter = $state.raw(OPEN_CHAPTER);
  const place = $derived(samplePlace(params, situation, chapter));
  const docKey = $derived(
    place.kind === "chapter" ? place.chapter.chapter_id : place.kind,
  );
  const crumb = $derived(
    place.kind === "draft"
      ? [SAMPLE_DRAFT_TITLE]
      : [
          STORY_TITLE,
          VOLUME_TITLE,
          ...(place.kind === "chapter"
            ? [
                t("scene_forms.panel.chapter", {
                  chapter: place.chapter.chapter_no ?? "",
                }),
              ]
            : []),
        ],
  );
  const writable = $derived(canWrite(situation));
  const width = $derived(
    Math.min(
      PANEL_WIDTH.max,
      Math.max(
        PANEL_WIDTH.min,
        Number(params.get("width")) || PANEL_WIDTH.start,
      ),
    ),
  );

  let root = $state<HTMLElement>();
  let area = $state<HTMLElement>();
  let host = $state<{ docEditor(): DocEditorApi | null }>();
  let windowWidth = $state(0);
  let top = $state(0);
  let selection = $state.raw<TextSelectionInfo | null>(null);
  let picked = $state<string | null>(null);
  let dialogOpen = $state(false);
  let name = $state("");
  let opener: HTMLElement | undefined;

  // Như vùng viết thật: ngoài Chương hay khi Timeline tắt thì thanh chỉ có định dạng.
  const commands = $derived<readonly SelectionCommand[]>(
    writable && place.kind === "chapter" && situation !== "off"
      ? [
          {
            id: "scene",
            label: t("scene_forms.bar.create"),
            holding: dialogOpen,
            run: openDialog,
          },
        ]
      : [],
  );

  $effect(() => {
    void windowWidth;
    void situation;
    const view = root?.ownerDocument.defaultView;
    if (root && view) top = root.getBoundingClientRect().top + view.scrollY;
  });

  const docEditor = $derived(host?.docEditor() ?? null);
  const editor = () => docEditor?.editor;

  $effect(() => {
    const current = editor();
    if (!current) return;
    addPassageHighlight(current);
    const read = () => {
      selection = readSelection(current);
    };
    current.on("selectionUpdate", read);
    return () => {
      current.off("selectionUpdate", read);
      selection = null;
    };
  });

  $effect(() => {
    editor()?.setEditable(writable, false);
  });

  const pickedScene = $derived(
    store.scenes.find((scene) => scene.scene_id === picked),
  );

  // Tô lại khi đổi cảnh, và khi editor của Chương khác vừa dựng xong.
  $effect(() => {
    const current = editor();
    const passages =
      pickedScene && pickedScene.chapter_id === docKey
        ? placedParts(pickedScene)
        : [];
    if (!current) return;
    highlightPassages(current, passages);
    if (passages.length > 0)
      current.view.dom
        .querySelector("[data-scene-passage]")
        ?.scrollIntoView({ block: "nearest" });
  });

  function openDialog(from: HTMLElement): void {
    if (!selection) return;
    opener = from;
    name = sceneName(selection.text) || t("scene_forms.create.fallback");
    dialogOpen = true;
  }

  async function cancel(): Promise<void> {
    await tick();
    // Ô nhập trong hộp đã lấy vùng chọn của trang; dựng lại vùng chọn của bài rồi trả focus về nút.
    editor()?.view.focus();
    opener?.focus();
  }

  async function create(title: string): Promise<void> {
    if (!selection) return;
    const target = store;
    const { passage, to } = selection;
    const scene = target.addScene(title, docKey, passage);
    dialogOpen = false;
    toastUndo(
      t("scene_forms.toast.created", { name: title }),
      "scene_forms.toast.created_undone",
      () => removeScene(target, scene),
    );
    await tick();
    const current = editor();
    current?.commands.setTextSelection(to);
    current?.view.focus();
  }

  function removeScene(target: typeof store, scene: SceneItem): void {
    target.removeScene(scene.scene_id);
    if (picked === scene.scene_id) picked = null;
  }

  function addPlan(title: string): void {
    const target = store;
    const scene = target.addScene(
      title,
      place.kind === "chapter" ? docKey : null,
      null,
    );
    toastUndo(
      t("scene_forms.toast.planned"),
      "scene_forms.toast.planned_undone",
      () => removeScene(target, scene),
    );
  }

  const neighbour = (step: -1 | 1) =>
    neighbourChapter(SAMPLE_CHAPTERS, chapter.chapter_id, step);

  function step(by: -1 | 1): void {
    const next = neighbour(by);
    if (!next) return;
    picked = null;
    chapter = next;
  }
</script>

<svelte:window bind:innerWidth={windowWidth} />

<div class="sample" bind:this={root} style:--top={`${top}px`}>
  <div class="notices"><ViewStateNotice state={situation} /></div>
  <div class="split" style:--panel={`${width}px`}>
    <div class="writing" bind:this={area} data-writing>
      <p class="crumb">{crumb.join(" › ")}</p>
      {#if situation === "loading"}
        <LoadingState />
      {:else if place.kind === "no_chapter"}
        <p class="message">{t("scene_forms.no_chapter")}</p>
      {:else}
        {#key docKey}
          {@const key = docKey}
          <DocEditor
            bind:this={host}
            content={store.text(key)}
            label={t("scene_forms.page.editor")}
            lang="vi"
            onChange={(content: DocContent) => store.keepText(key, content)}
          />
        {/key}
        {#if docEditor}
          {#key docEditor}
            <SelectionLayer
              {docEditor}
              {area}
              editable={writable}
              finding={false}
              {commands}
              onrefused={(action: "copy" | "paste") =>
                showToast({ message: t(`studio.selection.${action}_failed`) })}
            />
          {/key}
        {/if}
      {/if}
      <!-- Trong khung viết như màn thật, để thanh nổi còn đó khi hộp đóng và trả focus về nút. -->
      {#if place.kind === "chapter" && selection}
        <CreateSceneDialog
          bind:open={dialogOpen}
          bind:name
          chapter={place.chapter}
          passage={selection.passage}
          timeline={STORY_TITLE}
          oncancel={() => void cancel()}
          oncreate={(title: string) => void create(title)}
        />
      {/if}
    </div>
    <aside aria-label={t("scene_forms.panel.title")}>
      <ScenePanel
        {place}
        scenes={store.scenes}
        {situation}
        {picked}
        showNotice={false}
        hasPrevious={neighbour(-1) !== undefined}
        hasNext={neighbour(1) !== undefined}
        onstep={step}
        onpick={(key: string | null) => (picked = key)}
        onaddplan={addPlan}
      />
    </aside>
  </div>
</div>

<style>
  .sample {
    display: flex;
    flex-direction: column;
    block-size: calc(100vh - var(--top));
    overflow: hidden;
  }

  .notices :global(> *) {
    margin: var(--space-3) var(--space-6);
  }

  .split {
    display: grid;
    flex: 1;
    grid-template-columns: minmax(0, 1fr) var(--panel);
    min-block-size: 0;
  }

  .writing {
    position: relative;
    overflow: auto;
    padding: var(--space-5) var(--space-6);
    background: var(--color-paper);
  }

  /* Nền như vùng chọn của bản sao (`.selb`, 22% màu nhấn). */
  .writing :global(.scene-passage) {
    background: color-mix(in srgb, var(--color-accent) 22%, transparent);
  }

  aside {
    overflow: auto;
    border-inline-start: var(--border-width) solid var(--color-line);
    background: var(--color-bg);
  }

  /* Lề của cột nằm ở ray công cụ; trang mẫu này không có ray nên tự đặt. */
  aside :global([data-scene-panel]) {
    padding: var(--space-4);
  }

  .crumb,
  .message {
    margin: 0 0 var(--space-4);
    color: var(--color-text-muted);
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
  }
</style>
