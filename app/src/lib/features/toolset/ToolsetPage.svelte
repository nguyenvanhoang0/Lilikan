<!--
  Bộ công cụ của Truyện, của một Quyển, hoặc mặc định cho Truyện mới (phiếu P-B84; A22 mục 1, A10 mục 1).
  Chỉ nhận dữ liệu và hàm xử lý qua props. Mỗi lần bấm mở xem trước cho đúng thay đổi đó; áp rồi mới đổi.
-->
<script lang="ts">
  import { onMount, tick } from "svelte";
  import { t } from "../../i18n/translate";
  import type { ViewState } from "../../shell/view-state";
  import ViewStateNotice from "../../shell/ViewStateNotice.svelte";
  import LoadingState from "../../ui/basic/LoadingState.svelte";
  import SegmentedControl from "../../ui/basic/SegmentedControl.svelte";
  import { usesDropdown } from "../../ui/overlay/choice";
  import Dropdown from "../../ui/overlay/Dropdown.svelte";
  import Picker from "../../ui/overlay/Picker.svelte";
  import {
    editTitle,
    kitSummary,
    lineLabel,
    lineText,
    type VolumeOption,
  } from "./labels";
  import { previewEdit } from "./preview";
  import PreviewDialog from "./PreviewDialog.svelte";
  import ToolRow from "./ToolRow.svelte";
  import {
    isVolume,
    kitOf,
    NEW_STORY_SCOPE,
    ownTools,
    statesOf,
    STORY_SCOPE,
    type Catalog,
    type ToolEdit,
    type ToolScope,
    type ToolsetSettings,
  } from "./toolset";

  interface Props {
    catalog: Catalog;
    settings: ToolsetSettings;
    scope: ToolScope;
    storyTitle: string;
    volumes: readonly VolumeOption[];
    // Số hồ sơ Wiki còn giữ khi tắt Wiki.
    wikiProfiles: number;
    situation: ViewState;
    // Cấu hình đã đổi ở nơi khác từ lúc màn này đọc.
    stale: boolean;
    // Mô-đun cần đánh dấu khi mở từ một công cụ khác.
    focusModule: string | null;
    // Mở từ «Xem cách bật gắn cảnh…» ở cột Timeline: nhắc mức cần cho tới khi Quyển đạt mức đó.
    fromScene: boolean;
    // Tên nơi đã mở màn, là nhãn của nút về.
    backTo: string;
    onscope: (scope: ToolScope) => void;
    onreload: () => void;
    // `title` là tên của thay đổi, để thông báo.
    onapply: (next: ToolsetSettings, title: string) => void;
    onback: () => void;
  }

  let {
    catalog,
    settings,
    scope,
    storyTitle,
    volumes,
    wikiProfiles,
    situation,
    stale,
    focusModule,
    fromScene,
    backTo,
    onscope,
    onreload,
    onapply,
    onback,
  }: Props = $props();

  let list = $state<HTMLElement>();
  let packField = $state<HTMLElement>();
  let packsOpen = $state(false);
  let previewing = $state(false);
  let edit = $state.raw<ToolEdit>();

  const readOnly = $derived(
    situation === "read_only" || situation === "busy" || situation === "locked",
  );
  const newStory = $derived(scope === NEW_STORY_SCOPE);
  const volume = $derived(volumes.find(({ id }) => id === scope));
  const kit = $derived(kitOf(settings, scope));
  const own = $derived(ownTools(settings, scope));
  const states = $derived(statesOf(catalog, settings, scope));
  const sceneHint = $derived(
    fromScene && volume && states.get("m04_tl")?.mode !== "adv"
      ? t("toolset.page.scene_hint", { volume: volume.title })
      : undefined,
  );
  const storyStates = $derived(statesOf(catalog, settings, STORY_SCOPE));
  const onCount = $derived(
    [...states.values()].filter(({ mode }) => mode !== "off").length,
  );

  const scopeOptions = $derived([
    { value: STORY_SCOPE, label: t("toolset.page.scope_story") },
    ...volumes.map(({ id, title }) => ({ value: id, label: title })),
  ]);
  const baseOptions = $derived(
    catalog.bases.map(({ key, name }) => ({ value: key, label: name })),
  );
  const packGroups = $derived(
    catalog.packGroups.map(({ key, name }) => ({
      title: name,
      options: catalog.packs
        .filter(({ group }) => group === key)
        .map((pack) => ({ value: pack.key, label: pack.name })),
    })),
  );

  const summary = $derived.by(() => {
    const text = kitSummary(catalog, kit);
    if (newStory) return t("toolset.page.new_story_text", { kit: text });
    return volume
      ? t("toolset.page.volume_text", {
          volume: volume.title,
          title: storyTitle,
          count: Object.keys(own).length,
        })
      : t("toolset.page.story_text", { title: storyTitle, kit: text });
  });

  // Tính lại từ cấu hình hiện tại: «Tải lại» đổi cấu hình thì tác động đổi theo.
  const preview = $derived(edit && previewEdit(catalog, settings, scope, edit));
  const title = $derived(edit ? editTitle(catalog, kit, scope, edit) : "");
  const lines = $derived(
    preview?.lines.map((line) => ({
      label: lineLabel(line),
      text: lineText(catalog, line, { storyTitle, volumes, wikiProfiles }),
    })) ?? [],
  );

  const pendingLevel = (id: string) =>
    previewing && edit?.kind === "level" && edit.module === id
      ? edit.level
      : undefined;

  const differs = (id: string): boolean | undefined =>
    isVolume(scope)
      ? id in own || states.get(id)?.mode !== storyStates.get(id)?.mode
      : undefined;

  const rowOf = (id: string) =>
    list?.querySelector<HTMLElement>(`[data-module="${id}"]`);

  onMount(() => {
    const target = focusModule === null ? undefined : rowOf(focusModule);
    target?.focus();
    target?.scrollIntoView({ block: "nearest" });
  });

  function ask(next: ToolEdit): void {
    edit = next;
    previewing = true;
  }

  // Bộ chọn gói vẫn mở sau mỗi lần bấm. Đóng nó và trả focus về nút trước, để hộp xem trước đóng thì còn chỗ về.
  async function askPacks(packs: string[]): Promise<void> {
    packsOpen = false;
    await tick();
    packField?.querySelector("button")?.focus();
    ask({ kind: "packs", packs });
  }

  async function apply(): Promise<void> {
    if (!preview || !edit) return;
    const name = title;
    const target = edit;
    const { next } = preview;
    // Hộp đóng và trả focus trước khi thông báo hiện, để Hoàn tác xong focus còn chỗ về.
    await tick();
    // «Đặt lại» và «Theo Truyện» biến mất sau khi áp.
    if (target.kind === "reset") rowOf(target.module)?.focus();
    onapply(next, name);
  }
</script>

<div class="page">
  <header>
    <button class="back" type="button" onclick={onback}>
      <svg viewBox="0 0 24 24" aria-hidden="true">
        <path d="M19 12H5M11 6l-6 6 6 6" />
      </svg>
      <span>{backTo}</span>
    </button>
    <h1>
      {t(newStory ? "toolset.page.new_story" : "toolset.page.title")}
    </h1>
    <p class="summary">{summary}</p>
  </header>
  <ViewStateNotice state={situation} />
  {#if situation === "loading"}
    <LoadingState />
  {:else}
    <div class="choices">
      {#if !newStory}
        <!-- Đổi phạm vi chỉ là xem, nên chỉ đọc vẫn đổi được. -->
        {#if usesDropdown(scopeOptions.length)}
          <Dropdown
            label={t("toolset.page.scope")}
            options={scopeOptions}
            value={scope}
            onchange={onscope}
          />
        {:else}
          <SegmentedControl
            label={t("toolset.page.scope")}
            options={scopeOptions}
            value={scope}
            onchange={onscope}
          />
        {/if}
      {/if}
      <Dropdown
        label={t("toolset.page.base")}
        options={baseOptions}
        disabled={readOnly || volume !== undefined}
        bind:value={() => kit.base, (base) => ask({ kind: "base", base })}
      />
      <span bind:this={packField}>
        <Picker
          multiple
          label={t("toolset.page.packs")}
          unit={t("toolset.page.pack_unit")}
          groups={packGroups}
          disabled={readOnly || volume !== undefined}
          bind:open={packsOpen}
          bind:value={
            () => [...kit.packs], (packs: string[]) => void askPacks(packs)
          }
        />
      </span>
      {#if volume}
        <p class="note">{t("toolset.page.volume_note")}</p>
      {/if}
    </div>
    {#if sceneHint}
      <div class="hint" role="status">
        <svg viewBox="0 0 24 24" aria-hidden="true">
          <path d="M12 4 2.5 20h19L12 4ZM12 10v4M12 17h.01" />
        </svg>
        <span>{sceneHint}</span>
      </div>
    {/if}
    <h2>
      {t("toolset.list.title")}
      <small>
        {t("toolset.list.count", {
          on: onCount,
          total: catalog.modules.length,
        })}
      </small>
    </h2>
    <ul aria-label={t("toolset.list.title")} bind:this={list}>
      {#each catalog.modules as module (module.id)}
        {@const state = states.get(module.id)}
        {#if state}
          <ToolRow
            {module}
            {state}
            own={module.id in own}
            different={differs(module.id)}
            pending={pendingLevel(module.id)}
            {readOnly}
            marked={module.id === focusModule}
            onedit={ask}
          />
        {/if}
      {/each}
    </ul>
  {/if}
</div>

<PreviewDialog
  bind:open={previewing}
  {title}
  scopeName={newStory
    ? t("toolset.page.new_story")
    : (volume?.title ?? storyTitle)}
  {lines}
  unchanged={preview?.unchanged ?? false}
  {stale}
  {onreload}
  onapply={() => void apply()}
/>

<style>
  .page {
    /* A22: danh sách công cụ rộng tối đa 1000 px; khung của vỏ rộng hơn. */
    --page-width: 1000px;
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
    max-inline-size: var(--page-width);
  }

  header {
    min-inline-size: 0;
  }

  /* A22 `.bk-back`: cao 28 px, không viền, lùi ra để chữ thẳng mép tiêu đề. */
  .back {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    max-inline-size: 100%;
    min-block-size: calc(var(--space-5) + var(--space-1));
    margin-inline-start: calc(var(--space-1) * -1);
    padding: 0 var(--space-1);
    border: 0;
    border-radius: var(--radius-control);
    background: transparent;
    color: var(--color-text);
    font-family: var(--font-ui);
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
    cursor: pointer;
  }

  .back:hover {
    background: var(--color-selected);
  }

  .back:focus-visible {
    outline: var(--focus-ring-width) solid var(--color-focus);
  }

  .back span {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  svg {
    flex: none;
    inline-size: var(--space-4);
    block-size: var(--space-4);
    fill: none;
    stroke: currentColor;
    stroke-width: 1.7;
    stroke-linecap: round;
    stroke-linejoin: round;
  }

  .hint {
    display: flex;
    align-items: center;
    gap: var(--space-3);
    padding: var(--space-2) var(--space-3);
    border: var(--border-width) solid
      color-mix(in srgb, var(--color-warm) 28%, transparent);
    border-radius: var(--radius-control);
    background: color-mix(in srgb, var(--color-warm) 10%, var(--color-paper));
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
  }

  .hint svg {
    color: var(--color-warm);
  }

  .note {
    margin: 0;
    color: var(--color-text-muted);
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
  }

  /* A22 `.lhd .h1`: 30 px. */
  h1 {
    margin: 0;
    font-size: calc(var(--font-size-heading) * 2);
    line-height: var(--control-height);
  }

  .summary {
    margin: var(--space-1) 0 0;
    color: var(--color-text-muted);
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
    overflow-wrap: anywhere;
  }

  .choices {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-2) var(--space-3);
  }

  .choices span {
    min-inline-size: 0;
  }

  h2 {
    margin: 0;
    font-size: var(--font-size-heading);
    line-height: var(--line-height-heading);
    font-weight: var(--font-weight-strong);
  }

  h2 small {
    margin-inline-start: var(--space-2);
    color: var(--color-text-muted);
    font-size: var(--font-size-secondary);
    font-weight: var(--font-weight-regular);
  }

  ul {
    margin: 0;
    padding: 0;
    list-style: none;
  }
</style>
