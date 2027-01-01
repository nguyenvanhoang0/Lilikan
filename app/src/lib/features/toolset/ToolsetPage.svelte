<!--
  Bộ công cụ của Truyện, của một Quyển, hoặc mặc định cho Truyện mới (phiếu P-B84; A22 mục 1, A10 mục 1).
  Chỉ nhận dữ liệu và hàm xử lý qua props. Mỗi lần bấm mở xem trước cho đúng thay đổi đó; áp rồi mới đổi.
-->
<script lang="ts">
  import { tick } from "svelte";
  import { t } from "../../i18n/translate";
  import type { ViewState } from "../../shell/view-state";
  import ViewStateNotice from "../../shell/ViewStateNotice.svelte";
  import type { CfgToolsGetRes } from "../../types/gen/CfgToolsGetRes";
  import ErrorState from "../../ui/basic/ErrorState.svelte";
  import LoadingState from "../../ui/basic/LoadingState.svelte";
  import SegmentedControl from "../../ui/basic/SegmentedControl.svelte";
  import { usesDropdown } from "../../ui/overlay/choice";
  import Dropdown from "../../ui/overlay/Dropdown.svelte";
  import Picker from "../../ui/overlay/Picker.svelte";
  import { CATALOG } from "./catalog";
  import type { ToolsetChange } from "./change.svelte";
  import {
    baseName,
    editTitle,
    kitSummary,
    lineLabel,
    lineText,
    packGroupName,
    packName,
    type VolumeOption,
  } from "./labels";
  import { previewLines } from "./preview";
  import PreviewDialog from "./PreviewDialog.svelte";
  import ToolRow from "./ToolRow.svelte";
  import {
    kitAt,
    NEW_STORY_SCOPE,
    readStates,
    STORY_SCOPE,
    type ToolEdit,
    type ToolScope,
  } from "./toolset";

  interface Props {
    // Cấu hình của `shownScope`; trống khi chưa đọc xong lần đầu.
    tools: CfgToolsGetRes | null;
    // Có khi `shownScope` là một Quyển.
    storyTools: CfgToolsGetRes | null;
    // Phạm vi đang chọn. Khác `shownScope` khi đang đọc phạm vi mới.
    scope: ToolScope;
    shownScope: ToolScope;
    // Không có Truyện thì chỉ có «Mặc định cho Truyện mới».
    storyTitle: string | null;
    volumes: readonly VolumeOption[];
    change: ToolsetChange;
    situation: ViewState;
    // Lỗi đọc cấu hình của phạm vi đang chọn.
    error: unknown;
    // Mô-đun cần đánh dấu khi mở từ một công cụ khác.
    focusModule: string | null;
    // Mở từ «Xem cách bật gắn cảnh…» ở cột Timeline: nhắc mức cần cho tới khi Quyển đạt mức đó.
    fromScene: boolean;
    // Tên nơi đã mở màn, là nhãn của nút về.
    backTo: string;
    onscope: (scope: ToolScope) => void;
    onretry: () => void;
    onask: (edit: ToolEdit) => void;
    onreload: () => Promise<void>;
    // `title` là tên của thay đổi, để thông báo. Trả `true` khi đã áp.
    onapply: (title: string) => Promise<boolean>;
    oncancel: () => void;
    onback: () => void;
  }

  let {
    tools,
    storyTools,
    scope,
    shownScope,
    storyTitle,
    volumes,
    change,
    situation,
    error,
    focusModule,
    fromScene,
    backTo,
    onscope,
    onretry,
    onask,
    onreload,
    onapply,
    oncancel,
    onback,
  }: Props = $props();

  let list = $state<HTMLElement>();
  let packField = $state<HTMLElement>();
  let packsOpen = $state(false);

  const loading = $derived(
    situation === "loading" || (tools === null && error === null),
  );
  // Đang đọc phạm vi mới thì hàng còn là của phạm vi cũ, nên chưa cho đổi.
  const readOnly = $derived(
    situation === "read_only" ||
      situation === "busy" ||
      situation === "locked" ||
      scope !== shownScope,
  );
  const newStory = $derived(shownScope === NEW_STORY_SCOPE);
  const volume = $derived(volumes.find(({ id }) => id === shownScope));
  // Quyển dùng cách viết và gói của Truyện.
  const kit = $derived(kitAt(shownScope, (storyTools ?? tools)?.kit ?? null));
  const own = $derived(tools?.own_modules ?? []);
  const states = $derived(tools ? readStates(tools) : undefined);
  const storyStates = $derived(storyTools ? readStates(storyTools) : undefined);
  const sceneHint = $derived(
    fromScene && volume && states?.get("m04_tl")?.mode !== "adv"
      ? t("toolset.page.scene_hint", { volume: volume.title })
      : undefined,
  );
  const onCount = $derived(
    [...(states?.values() ?? [])].filter(({ mode }) => mode !== "off").length,
  );

  const scopeOptions = $derived([
    { value: STORY_SCOPE, label: t("toolset.page.scope_story") },
    ...volumes.map(({ id, title }) => ({ value: id, label: title })),
    { value: NEW_STORY_SCOPE, label: t("toolset.page.new_story") },
  ]);
  const baseOptions = $derived([
    ...(kit.base === null
      ? [{ value: "", label: t("toolset.page.base_received") }]
      : []),
    ...CATALOG.bases.map(({ key }) => ({ value: key, label: baseName(key) })),
  ]);
  const packGroups = CATALOG.packGroups.map(({ key }) => ({
    title: packGroupName(key),
    options: CATALOG.packs
      .filter(({ group }) => group === key)
      .map((pack) => ({ value: pack.key, label: packName(pack.key) })),
  }));

  const summary = $derived.by(() => {
    const text = kitSummary(kit);
    if (newStory) return t("toolset.page.new_story_text", { kit: text });
    const title = storyTitle ?? "";
    return volume
      ? t("toolset.page.volume_text", {
          volume: volume.title,
          title,
          count: own.length,
        })
      : t("toolset.page.story_text", { title, kit: text });
  });

  const title = $derived(
    change.edit ? editTitle(kit, shownScope, change.edit) : "",
  );
  const preview = $derived(
    change.edit && change.read.status === "ready"
      ? previewLines(shownScope, change.edit, change.read.result)
      : undefined,
  );
  const lines = $derived(
    preview?.lines.map((line) => ({
      label: lineLabel(line),
      text: lineText(line, { storyTitle: storyTitle ?? "", volumes }),
    })) ?? [],
  );

  const pendingLevel = (id: string) =>
    change.open && change.edit?.kind === "level" && change.edit.module === id
      ? change.edit.level
      : undefined;

  const differs = (id: string): boolean | undefined =>
    storyStates
      ? own.includes(id) || states?.get(id)?.mode !== storyStates.get(id)?.mode
      : undefined;

  const rowOf = (id: string) =>
    list?.querySelector<HTMLElement>(`[data-module="${id}"]`);

  // Danh sách hiện sau lần đọc đầu; chỉ đưa focus tới hàng cần xem một lần.
  let pointed = false;
  $effect(() => {
    if (!list || pointed || focusModule === null) return;
    pointed = true;
    const target = rowOf(focusModule);
    target?.focus();
    target?.scrollIntoView({ block: "nearest" });
  });

  // Bộ chọn gói vẫn mở sau mỗi lần bấm. Đóng nó và trả focus về nút trước, để hộp xem trước đóng thì còn chỗ về.
  async function askPacks(packs: string[]): Promise<void> {
    packsOpen = false;
    await tick();
    packField?.querySelector("button")?.focus();
    onask({ kind: "packs", packs });
  }

  async function apply(): Promise<void> {
    const target = change.edit;
    if (!(await onapply(title))) return;
    await tick();
    // «Đặt lại» và «Theo Truyện» biến mất sau khi áp.
    if (target?.kind === "reset") rowOf(target.module)?.focus();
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
  {#if loading}
    <LoadingState />
  {:else}
    <div class="choices">
      {#if storyTitle !== null}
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
      {#if error === null}
        <Dropdown
          label={t("toolset.page.base")}
          options={baseOptions}
          disabled={readOnly || volume !== undefined}
          bind:value={
            () => kit.base ?? "", (base) => onask({ kind: "base", base })
          }
        />
        <span bind:this={packField}>
          <Picker
            multiple
            label={t("toolset.page.packs")}
            unit={t("toolset.page.pack_unit")}
            groups={packGroups}
            disabled={readOnly || volume !== undefined || kit.base === null}
            bind:open={packsOpen}
            bind:value={
              () => [...kit.packs], (packs: string[]) => void askPacks(packs)
            }
          />
        </span>
        {#if volume}
          <p class="note">{t("toolset.page.volume_note")}</p>
        {:else if kit.base === null}
          <p class="note">{t("toolset.page.packs_need_base")}</p>
        {/if}
      {/if}
    </div>
    {#if error !== null}
      <ErrorState {error} {onretry} />
    {:else}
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
            total: CATALOG.modules.length,
          })}
        </small>
      </h2>
      <ul aria-label={t("toolset.list.title")} bind:this={list}>
        {#each CATALOG.modules as module (module.id)}
          {@const state = states?.get(module.id)}
          {#if state}
            <ToolRow
              {module}
              {state}
              own={own.includes(module.id)}
              different={differs(module.id)}
              pending={pendingLevel(module.id)}
              {readOnly}
              marked={module.id === focusModule}
              onedit={onask}
            />
          {/if}
        {/each}
      </ul>
    {/if}
  {/if}
</div>

<PreviewDialog
  bind:open={change.open}
  {title}
  scopeName={newStory
    ? t("toolset.page.new_story")
    : (volume?.title ?? storyTitle ?? "")}
  {lines}
  stillRecording={preview?.lines.some(
    (line) => line.kind === "off" && line.module === "m08_journey",
  ) ?? false}
  unchanged={preview?.unchanged ?? false}
  loading={change.open && change.read.status === "loading"}
  failure={change.read.status === "failed"
    ? change.read.error
    : change.applyError}
  ready={change.read.status === "ready"}
  stale={change.stale}
  applying={change.applying}
  onreload={() => void onreload()}
  onapply={() => void apply()}
  {oncancel}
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
