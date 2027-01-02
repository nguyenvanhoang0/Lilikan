<!--
  Bộ công cụ của Truyện, của một Quyển, hoặc mặc định cho Truyện mới (phiếu P-B84; A22 mục 1, A10 mục 1).
  Chỉ nhận dữ liệu và hàm xử lý qua props. Mỗi lần bấm mở xem trước cho đúng thay đổi đó; áp rồi mới đổi.
-->
<script lang="ts">
  import { tick, untrack } from "svelte";
  import { t } from "../../i18n/translate";
  import type { ViewState } from "../../shell/view-state";
  import ViewStateNotice from "../../shell/ViewStateNotice.svelte";
  import type { CfgToolsGetRes } from "../../types/gen/CfgToolsGetRes";
  import ErrorState from "../../ui/basic/ErrorState.svelte";
  import LoadingState from "../../ui/basic/LoadingState.svelte";
  import Button from "../../ui/basic/Button.svelte";
  import SegmentedControl from "../../ui/basic/SegmentedControl.svelte";
  import { usesDropdown } from "../../ui/overlay/choice";
  import Dropdown from "../../ui/overlay/Dropdown.svelte";
  import { isComposing } from "../../ui/overlay/keyboard";
  import Picker from "../../ui/overlay/Picker.svelte";
  import { bringsJourney, CATALOG, isStoryWide, JOURNEY } from "./catalog";
  import type { ToolsetChange } from "./change.svelte";
  import {
    baseLabel,
    baseName,
    editTitle,
    featureNames,
    kitSummary,
    lineLabel,
    lineText,
    packDescription,
    packGroupName,
    packName,
    type VolumeOption,
  } from "./labels";
  import { previewLines } from "./preview";
  import PreviewDialog from "./PreviewDialog.svelte";
  import ToolRow from "./ToolRow.svelte";
  import ToolsetHeader from "./ToolsetHeader.svelte";
  import {
    isVolume,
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
    // Tên nơi đã mở màn, là nhãn của nút về.
    backTo: string;
    // Địa chỉ của «Thư viện chức năng»; màn mẫu không có.
    allFeaturesHref?: string;
    onscope: (scope: ToolScope) => void;
    onretry: () => void;
    // `journey`: gói vừa thêm có Hành trình viết mà Thư viện đang tắt, và dòng bật kèm đánh dấu sẵn hay không.
    onask: (edit: ToolEdit, journey: boolean | null) => void;
    onreload: () => Promise<void>;
    // `title` là tên của thay đổi, để thông báo. Trả `true` khi đã áp.
    onapply: (title: string) => Promise<boolean>;
    oncancel: () => void;
    // Mở công tắc Hành trình viết của cả Thư viện.
    onjourney?: () => void;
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
    backTo,
    allFeaturesHref,
    onscope,
    onretry,
    onask,
    onreload,
    onapply,
    oncancel,
    onjourney,
    onback,
  }: Props = $props();

  let list = $state<HTMLElement>();
  let packField = $state<HTMLElement>();
  let packsOpen = $state(false);
  let header = $state<{ focus: () => void }>();

  const loading = $derived(
    situation === "loading" || (tools === null && error === null),
  );
  // Đang đọc phạm vi vừa chọn: đầu trang theo phạm vi mới, danh sách của phạm vi cũ thì cất đi.
  const switching = $derived(scope !== shownScope && error === null);
  let slow = $state(false);
  $effect(() => {
    if (!switching) return;
    const timer = globalThis.setTimeout(() => (slow = true), 200);
    return () => {
      globalThis.clearTimeout(timer);
      slow = false;
    };
  });
  const readOnly = $derived(
    situation === "read_only" || situation === "busy" || situation === "locked",
  );
  const newStory = $derived(scope === NEW_STORY_SCOPE);
  const volume = $derived(volumes.find(({ id }) => id === scope));
  // Quyển dùng cách viết và gói của Truyện.
  const kit = $derived(kitAt(shownScope, storyTools ?? tools));
  const own = $derived(tools?.own_modules ?? []);
  const states = $derived(
    tools ? readStates(tools, isVolume(shownScope)) : undefined,
  );
  const storyStates = $derived(storyTools ? readStates(storyTools) : undefined);
  // Mặc định cho Truyện mới không đổi Hành trình viết của Thư viện, nên không có dòng đó.
  const modules = $derived(
    CATALOG.modules.filter(
      ({ id }) => id !== JOURNEY || shownScope !== NEW_STORY_SCOPE,
    ),
  );
  const onCount = $derived(
    modules.filter(({ id }) => (states?.get(id)?.mode ?? "off") !== "off")
      .length,
  );
  const follows = (id: string): "story" | "library" | undefined => {
    if (id === JOURNEY) return "library";
    return volume && isStoryWide(id) ? "story" : undefined;
  };

  const scopeOptions = $derived([
    { value: STORY_SCOPE, label: t("toolset.page.scope_story") },
    ...volumes.map(({ id, title }) => ({ value: id, label: title })),
    { value: NEW_STORY_SCOPE, label: t("toolset.page.new_story") },
  ]);
  const baseOptions = $derived([
    ...(kit.base === null ? [{ value: "", label: baseLabel(kit) }] : []),
    ...CATALOG.bases.map(({ key }) => ({
      value: key,
      label: key === kit.base ? baseLabel(kit) : baseName(key),
    })),
  ]);
  const packGroups = CATALOG.packGroups.map(({ key }) => ({
    title: packGroupName(key),
    options: CATALOG.packs
      .filter(({ group }) => group === key)
      .map((pack) => ({
        value: pack.key,
        label: packName(pack.key),
        description: packDescription(pack),
      })),
  }));

  const summary = $derived.by(() => {
    // Chưa đọc được cấu hình của phạm vi này thì chỉ ghi tên, không ghi cách viết của nơi khác.
    if (switching || error !== null) {
      const title = storyTitle ?? "";
      if (volume)
        return t("toolset.page.volume_only", { volume: volume.title, title });
      return newStory || !title ? "" : t("toolset.page.story_only", { title });
    }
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

  function askPack(packs: string[]): void {
    // Ở Truyện thì đánh dấu sẵn; mặc định cho Truyện mới không đổi công cụ của Thư viện trừ khi tác giả đánh dấu.
    const offers =
      bringsJourney(kit.packs, packs) && states?.get(JOURNEY)?.mode === "off";
    onask({ kind: "packs", packs }, offers ? !newStory : null);
  }

  const rowOf = (id: string) =>
    list?.querySelector<HTMLElement>(`[data-module="${id}"]`);

  // Danh sách hiện sau mỗi lần đọc một phạm vi; chỉ đưa focus tới hàng cần xem một lần.
  let pointTo = untrack(() => focusModule);
  $effect(() => {
    if (!list || pointTo === null) return;
    const target = rowOf(pointTo);
    pointTo = null;
    target?.focus();
    target?.scrollIntoView({ block: "nearest" });
  });

  function follow(id: string): void {
    if (id === JOURNEY) onjourney?.();
    else {
      pointTo = id;
      onscope(STORY_SCOPE);
    }
  }

  // Esc là «Quay lại», khi không hộp hay menu nào mở và không đang ghép chữ. Lớp nổi nhận Esc trước thì đã đánh dấu
  // sự kiện.
  function onkeydown(event: KeyboardEvent): void {
    if (event.key !== "Escape" || event.defaultPrevented || isComposing(event))
      return;
    const page = globalThis.document;
    if (page.querySelector("dialog[open], :popover-open:not([data-icon-tip])"))
      return;
    event.preventDefault();
    onback();
  }

  // Bộ chọn gói vẫn mở sau mỗi lần bấm. Đóng nó và trả focus về nút trước, để hộp xem trước đóng thì còn chỗ về.
  async function askPacks(packs: string[]): Promise<void> {
    packsOpen = false;
    await tick();
    packField?.querySelector("button")?.focus();
    askPack(packs);
  }

  // Đọc được thì khối lỗi mất cùng nút vừa bấm.
  function retry(): void {
    header?.focus();
    onretry();
  }

  async function apply(): Promise<void> {
    const target = change.edit;
    if (!(await onapply(title))) return;
    await tick();
    // «Đặt lại» và «Theo Truyện» biến mất sau khi áp.
    if (target?.kind === "reset") rowOf(target.module)?.focus();
  }
</script>

<svelte:window {onkeydown} />

<div class="page">
  <ToolsetHeader
    bind:this={header}
    {backTo}
    title={t(newStory ? "toolset.page.new_story" : "toolset.page.title")}
    summary={loading ? "" : summary}
    {onback}
  />
  <ViewStateNotice state={situation} />
  {#if loading}
    <div aria-busy="true"><LoadingState /></div>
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
          <span class="scope">
            <span class="note" aria-hidden="true">
              {t("toolset.page.scope")}
            </span>
            <SegmentedControl
              label={t("toolset.page.scope")}
              options={scopeOptions}
              value={scope}
              onchange={onscope}
            />
          </span>
        {/if}
      {/if}
      {#if error === null && !switching}
        <Dropdown
          label={t("toolset.page.base")}
          options={baseOptions}
          disabled={readOnly || volume !== undefined}
          bind:value={
            () => kit.base ?? "", (base) => onask({ kind: "base", base }, null)
          }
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
        {:else if kit.outdated && kit.base !== null}
          {@const base = kit.base}
          <div class="outdated">
            <p class="note">{t("toolset.page.kit_outdated")}</p>
            <Button
              label={t("toolset.page.kit_outdated_action")}
              disabled={readOnly}
              onclick={() => onask({ kind: "base", base }, null)}
            />
          </div>
        {/if}
      {/if}
    </div>
    {#if error !== null}
      <ErrorState {error} onretry={retry} />
      <p class="note">{t("toolset.page.nothing_changed")}</p>
    {:else if switching}
      <div aria-busy="true" data-scope-loading>
        {#if slow}<LoadingState />{/if}
      </div>
    {:else}
      <h2>
        {t("toolset.list.title")}
        <small>
          {t("toolset.list.count", {
            on: onCount,
            total: modules.length,
          })}
        </small>
      </h2>
      <ul aria-label={t("toolset.list.title")} bind:this={list}>
        {#each modules as module (module.id)}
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
              follows={follows(module.id)}
              onfollow={() => follow(module.id)}
              onedit={(edit: ToolEdit) => onask(edit, null)}
            />
          {/if}
        {/each}
      </ul>
      {#if allFeaturesHref}
        <p class="note">
          {t("toolset.page.all_features_lead")}
          <a href={allFeaturesHref}>{t("toolset.page.all_features")}</a>
        </p>
      {/if}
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
  waiting={preview && preview.waiting.length > 0
    ? t("toolset.preview.waiting", { names: featureNames(preview.waiting) })
    : undefined}
  journey={change.journey}
  onjourney={(on: boolean) => change.setJourney(on)}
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

  .scope,
  .outdated {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-2);
  }

  a {
    color: var(--color-accent);
  }

  a:focus-visible {
    border-radius: var(--radius-control);
    outline: var(--focus-ring-width) solid var(--color-focus);
  }

  .note {
    margin: 0;
    color: var(--color-text-muted);
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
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
