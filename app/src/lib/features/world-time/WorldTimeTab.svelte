<!-- Tab Timeline theo thời gian thế giới (phiếu P-E23): trục, cảnh chưa đặt được, danh sách và hộp Gắn thời gian. Dữ
     liệu và việc ghi đều qua props, phiếu nối lệnh chỉ thay nguồn. -->
<script lang="ts">
  import { tick, untrack } from "svelte";
  import { t } from "../../i18n/translate";
  import type { ViewState } from "../../shell/view-state";
  import ViewStateNotice from "../../shell/ViewStateNotice.svelte";
  import EmptyState from "../../ui/basic/EmptyState.svelte";
  import LoadingState from "../../ui/basic/LoadingState.svelte";
  import SegmentedControl from "../../ui/basic/SegmentedControl.svelte";
  import MethodChoice from "./MethodChoice.svelte";
  import SceneTable from "./SceneTable.svelte";
  import TimeDialog from "./TimeDialog.svelte";
  import WorldAxis from "./WorldAxis.svelte";
  import {
    WORLD,
    type CalendarView,
    type EndResult,
    type TimeChange,
    type WorldScene,
  } from "./world-time";

  interface Props {
    scenes: readonly WorldScene[];
    calendars: readonly CalendarView[];
    situation: ViewState;
    lock: "read_only" | "off" | "no_timeline" | null;
    // Mở sẵn hộp của cảnh này.
    initialSceneId: string | null;
    preview: (sceneId: string, start: number) => EndResult | null;
    // null là xóa giờ.
    onsave: (scene: WorldScene, change: TimeChange | null) => void;
  }

  let {
    scenes,
    calendars,
    situation,
    lock,
    initialSceneId,
    preview,
    onsave,
  }: Props = $props();

  let method = $state(WORLD);
  let spacing = $state<"even" | "scaled">("even");
  let axis = $state<{ focusScene: (sceneId: string) => boolean }>();
  let root = $state<HTMLElement>();
  let open = $state(false);
  let opened = $state.raw<{ scene: WorldScene; edge: "start" | "end" } | null>(
    null,
  );

  const loading = $derived(situation === "loading");
  const placed = $derived(scenes.some((scene) => scene.start));
  const unplaced = $derived(scenes.filter((scene) => !scene.start));
  const lockNote = $derived(
    lock === null
      ? ""
      : t(
          lock === "read_only"
            ? "loi.vault.read_only"
            : `world_time.lock.${lock}`,
        ),
  );

  function openScene(sceneId: string, edge: "start" | "end" = "start"): void {
    const scene = scenes.find((item) => item.scene_id === sceneId);
    if (!scene) return;
    opened = { scene, edge };
    open = true;
  }

  untrack(() => {
    if (initialSceneId && !loading) openScene(initialSceneId);
  });

  // Nút đã mở hộp có thể biến mất sau khi lưu (cảnh rời «Chưa đặt được lên trục», chấm rời trục): đưa focus tới chỗ mới
  // của chính cảnh đó thay vì để rơi về đầu trang.
  $effect(() => {
    if (open || !opened) return;
    const { scene_id } = untrack(() => opened?.scene) ?? {};
    void tick().then(() => {
      // Hộp vừa đóng: nút trong hộp còn được tính là đang có focus tới lần vẽ kế.
      const focused = root?.ownerDocument.activeElement;
      const lost =
        focused?.matches("body, dialog:not([open]), dialog:not([open]) *") ??
        true;
      if (!scene_id || !lost) return;
      if (axis?.focusScene(scene_id)) return;
      // Không ở trên trục thì cảnh nằm ở «Chưa đặt được lên trục». Danh sách chỉ vẽ hàng đang thấy nên có thể thiếu nó.
      root
        ?.querySelector<HTMLElement>(`[data-unplaced-scene="${scene_id}"]`)
        ?.focus();
    });
  });

  function save(change: TimeChange | null): void {
    if (opened) onsave(opened.scene, change);
    open = false;
  }
</script>

<div class="world-time" bind:this={root} data-world-time>
  {#if lock === "off" || lock === "no_timeline"}
    <p class="notice" role="status">{lockNote}</p>
  {:else}
    <ViewStateNotice state={situation} />
  {/if}
  <h2>{t("world_time.title")}</h2>
  {#if loading}
    <LoadingState />
  {:else}
    <section class="box">
      {#if placed}
        <div class="bar">
          <span aria-hidden="true">{t("world_time.axis.spacing")}</span>
          <SegmentedControl
            label={t("world_time.axis.spacing")}
            options={[
              { value: "even", label: t("world_time.axis.even") },
              { value: "scaled", label: t("world_time.axis.scaled") },
            ]}
            value={spacing}
            onchange={(value: "even" | "scaled") => (spacing = value)}
          />
          <div class="show">
            <MethodChoice
              label={t("world_time.method.show")}
              {calendars}
              value={method}
              onchange={(value: string) => (method = value)}
            />
          </div>
        </div>
        <WorldAxis
          bind:this={axis}
          {scenes}
          {calendars}
          {method}
          scaled={spacing === "scaled"}
          onopen={(sceneId: string) => openScene(sceneId)}
        />
      {:else}
        <EmptyState
          title={t("world_time.empty.title")}
          description={t("world_time.empty.hint")}
          level={3}
        />
      {/if}
      {#if unplaced.length > 0}
        <div class="unplaced" data-unplaced>
          <span id="world-time-unplaced">{t("world_time.axis.unplaced")}</span>
          <div role="group" aria-labelledby="world-time-unplaced">
            {#each unplaced as scene (scene.scene_id)}
              <button
                type="button"
                data-unplaced-scene={scene.scene_id}
                onclick={() => openScene(scene.scene_id)}
              >
                {scene.title}
              </button>
            {/each}
          </div>
        </div>
      {/if}
    </section>
    <section class="box table">
      <SceneTable {scenes} {calendars} {method} onopen={openScene} />
    </section>
  {/if}
</div>

{#if opened}
  {#key opened}
    <TimeDialog
      bind:open
      scene={opened.scene}
      edge={opened.edge}
      {calendars}
      {lockNote}
      preview={(start: number) => preview(opened?.scene.scene_id ?? "", start)}
      onsave={save}
      onclear={() => save(null)}
    />
  {/key}
{/if}

<style>
  .world-time {
    display: flex;
    flex-direction: column;
    gap: var(--space-4);
    padding: var(--space-4) var(--space-5) var(--space-6);
  }

  h2 {
    margin: 0;
    font-size: var(--font-size-heading);
    font-weight: var(--font-weight-strong);
    line-height: var(--line-height-heading);
  }

  .notice {
    margin: 0;
    padding: var(--space-2) var(--space-3);
    border: var(--border-width) solid var(--color-line);
    border-radius: var(--radius-control);
    background: var(--color-selected);
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
  }

  .box {
    padding: var(--space-3) var(--space-4) var(--space-4);
    border: var(--border-width) solid var(--color-line);
    border-radius: var(--radius-panel);
    background: var(--color-paper);
  }

  .table {
    padding: var(--space-2) 0 0;
    overflow: hidden;
  }

  .bar {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-2) var(--space-3);
    margin-block-end: var(--space-3);
  }

  .bar > span,
  .unplaced > span {
    color: var(--color-text-muted);
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
  }

  .show {
    margin-inline-start: auto;
  }

  .unplaced {
    display: flex;
    align-items: baseline;
    gap: var(--space-3);
    margin-block-start: var(--space-3);
  }

  .unplaced > span {
    flex: none;
  }

  .unplaced > div {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-2);
    max-block-size: calc(var(--control-height) * 3);
    padding: var(--focus-ring-width);
    overflow-y: auto;
  }

  .unplaced button {
    min-block-size: var(--space-6);
    padding: 0 var(--space-3);
    border: var(--border-width) dashed var(--color-text-muted);
    border-radius: var(--radius-control);
    background: transparent;
    color: var(--color-text);
    font: inherit;
    font-size: var(--font-size-secondary);
    cursor: pointer;
  }

  .unplaced button:hover {
    background: var(--color-selected);
  }

  .unplaced button:focus-visible {
    outline: var(--focus-ring-width) solid var(--color-focus);
  }
</style>
