<!--
  Bộ công cụ của Truyện, của một Quyển, hoặc mặc định cho Truyện mới (phiếu P-B84; A22 mục 1, A10 mục 1).
  Chỉ nhận dữ liệu và hàm xử lý qua props. Mỗi lần bấm mở xem trước cho đúng thay đổi đó; áp rồi mới đổi.
-->
<script lang="ts">
  import { onMount, tick } from "svelte";
  import { t } from "../../i18n/translate";
  import type { ViewState } from "../../shell/view-state";
  import ViewStateNotice from "../../shell/ViewStateNotice.svelte";
  import Button from "../../ui/basic/Button.svelte";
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
    <Button label={t("toolset.page.back")} onclick={onback} />
    <div>
      <h1>
        {t(newStory ? "toolset.page.new_story" : "toolset.page.title")}
      </h1>
      <p class="summary">{summary}</p>
    </div>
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
    </div>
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
    display: flex;
    align-items: flex-start;
    gap: var(--space-4);
  }

  header div {
    min-inline-size: 0;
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
