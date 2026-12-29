<!-- Cột Timeline: cảnh của Chương đang mở theo thứ tự đoạn (phiếu P-B71; A25 mục 2, T4 §3). Bấm cảnh thì nơi dùng tô
     đoạn; cảnh dự kiến chưa có đoạn nên không bấm được. -->
<script lang="ts">
  import { tick } from "svelte";
  import { t } from "../../i18n/translate";
  import type { ViewState } from "../../shell/view-state";
  import ViewStateNotice from "../../shell/ViewStateNotice.svelte";
  import Button from "../../ui/basic/Button.svelte";
  import LoadingState from "../../ui/basic/LoadingState.svelte";
  import { chapterLabel, placeLabel } from "./labels";
  import {
    canWrite,
    placedParts,
    scenesOfChapter,
    type SceneItem,
    type WritingPlace,
  } from "./scenes";

  interface Props {
    place: WritingPlace;
    scenes: readonly SceneItem[];
    situation: ViewState;
    // Cảnh đang được tô.
    picked: string | null;
    hasPrevious: boolean;
    hasNext: boolean;
    // Trang chứa cột đã có dải báo tình trạng kho thì cột không vẽ lại.
    showNotice?: boolean;
    // Dòng nhỏ đứng trước nhóm cảnh dự kiến; thiếu thì cảnh dự kiến nối liền danh sách.
    plannedLabel?: string;
    // Đang gửi một cảnh dự kiến.
    busy?: boolean;
    onstep: (step: -1 | 1) => void;
    onpick: (scene: SceneItem | null) => void;
    onaddplan: (name: string) => void;
  }

  let {
    place,
    scenes,
    situation,
    picked,
    hasPrevious,
    hasNext,
    showNotice = true,
    plannedLabel,
    busy = false,
    onstep,
    onpick,
    onaddplan,
  }: Props = $props();

  const chapter = $derived(place.kind === "chapter" ? place.chapter : null);
  const shown = $derived(scenesOfChapter(scenes, chapter?.chapter_id ?? null));
  const available = $derived(place.kind !== "draft");
  const planCount = $derived(
    shown.filter((scene) => scene.passage === null).length,
  );
  const pickedHere = $derived(
    shown.some(({ scene_id }) => scene_id === picked),
  );

  let steps = $state<HTMLElement>();
  let list = $state<HTMLElement>();

  // Tới Chương đầu hoặc cuối thì nút vừa bấm mờ đi và mất focus: đưa focus sang nút còn lại.
  async function step(by: -1 | 1): Promise<void> {
    onstep(by);
    await tick();
    if (by === 1 ? hasNext : hasPrevious) return;
    const [previous, next] = steps?.querySelectorAll("button") ?? [];
    (by === 1 ? previous : next)?.focus();
  }

  // Nút «Bỏ tô» biến mất sau khi bấm: đưa focus về cảnh vừa được tô.
  async function clear(): Promise<void> {
    const marked = list?.querySelector<HTMLElement>('[aria-pressed="true"]');
    onpick(null);
    await tick();
    marked?.focus();
  }
</script>

{#snippet plus()}
  <svg viewBox="0 0 24 24" aria-hidden="true">
    <path d="M12 5v14M5 12h14" />
  </svg>
{/snippet}
{#snippet left()}
  <svg viewBox="0 0 24 24" aria-hidden="true"><path d="m15 5-7 7 7 7" /></svg>
{/snippet}
{#snippet right()}
  <svg viewBox="0 0 24 24" aria-hidden="true"><path d="m9 5 7 7-7 7" /></svg>
{/snippet}

{#snippet places(scene: SceneItem)}
  {#each scene.parts ?? [scene.passage] as part, index (index)}
    {#if part !== null}<small>{placeLabel(scene, part)}</small>{/if}
  {/each}
{/snippet}

<div class="panel" data-scene-panel>
  {#if showNotice}<ViewStateNotice state={situation} />{/if}
  {#if situation === "off"}
    <p class="message" role="status">{t("loi.module.off")}</p>
  {:else if place.kind === "draft"}
    <p class="message">{t("scene_forms.draft")}</p>
  {/if}
  {#if available}
    <div class="head">
      {#if chapter}
        <div class="steps" bind:this={steps}>
          <Button
            label={t("scene_forms.panel.previous")}
            iconOnly
            icon={left}
            disabled={!hasPrevious}
            onclick={() => void step(-1)}
          />
          <b>{chapterLabel(chapter)}</b>
          <Button
            label={t("scene_forms.panel.next")}
            iconOnly
            icon={right}
            disabled={!hasNext}
            onclick={() => void step(1)}
          />
        </div>
      {/if}
      <Button
        label={t("scene_forms.panel.add_plan")}
        icon={plus}
        disabled={!canWrite(situation) ||
          situation === "loading" ||
          situation === "off"}
        {busy}
        onclick={() =>
          onaddplan(
            t("scene_forms.panel.plan_name", { number: planCount + 1 }),
          )}
      />
    </div>
    {#if situation === "loading"}
      <LoadingState />
    {:else}
      {#if place.kind === "no_chapter"}
        <p class="message">{t("scene_forms.no_chapter")}</p>
      {:else if shown.length === 0}
        <p class="message">{t("scene_forms.panel.empty")}</p>
      {/if}
      {#if shown.length > 0}
        <ul aria-label={t("scene_forms.panel.list")} bind:this={list}>
          {#each shown as scene, index (scene.scene_id)}
            {#if plannedLabel && scene.passage === null && shown[index - 1]?.passage !== null}
              <li class="group" data-planned-group>{plannedLabel}</li>
            {/if}
            <li>
              {#if placedParts(scene).length > 0}
                <button
                  type="button"
                  class="scene"
                  class:fresh={scene.fresh}
                  aria-pressed={picked === scene.scene_id}
                  data-scene={scene.scene_id}
                  onclick={() => onpick(scene)}
                >
                  <b>{scene.title}</b>
                  {@render places(scene)}
                </button>
              {:else}
                <div
                  class="scene"
                  class:planned={scene.passage === null}
                  class:fresh={scene.fresh}
                  data-scene={scene.scene_id}
                >
                  <b>{scene.title}</b>
                  {#if scene.passage === null}
                    <small>{t("scene_forms.panel.planned")}</small>
                  {:else}
                    {@render places(scene)}
                  {/if}
                </div>
              {/if}
            </li>
          {/each}
        </ul>
      {/if}
      {#if pickedHere}
        <div>
          <Button
            label={t("scene_forms.panel.clear")}
            onclick={() => void clear()}
          />
        </div>
      {/if}
    {/if}
  {/if}
</div>

<style>
  .panel {
    box-sizing: border-box;
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
    inline-size: 100%;
    padding: var(--space-3);
    font-family: var(--font-ui);
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
    color: var(--color-text);
  }

  .head {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-1);
  }

  /* `.btn.xs` của bản sao: cao 26 px, chữ 12 px, biểu tượng 14 px, để đầu cột vừa một hàng ở 280 px. */
  .head :global(button) {
    gap: var(--space-1);
    min-block-size: calc(var(--space-5) + var(--space-1) / 2);
    padding-inline: var(--space-2);
    font-size: var(--font-size-label);
    line-height: var(--line-height-label);
  }

  .steps :global(button) {
    inline-size: calc(var(--space-5) + var(--space-1) / 2);
    padding: 0;
  }

  .head svg {
    inline-size: calc(var(--space-3) + var(--space-1) / 2);
    block-size: calc(var(--space-3) + var(--space-1) / 2);
  }

  .steps {
    display: flex;
    align-items: center;
    gap: var(--space-1);
  }

  b {
    font-weight: var(--font-weight-strong);
  }

  .message {
    margin: 0;
    color: var(--color-text-muted);
  }

  ul {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
    margin: 0;
    padding: 0;
    list-style: none;
  }

  .group {
    color: var(--color-text-muted);
    font-size: var(--font-size-label);
    line-height: var(--line-height-label);
  }

  .scene {
    box-sizing: border-box;
    display: block;
    inline-size: 100%;
    padding: var(--space-2) var(--space-3);
    border: var(--border-width) solid var(--color-line);
    border-radius: var(--radius-control);
    background: var(--color-paper);
    color: inherit;
    font: inherit;
    text-align: start;
    overflow-wrap: anywhere;
  }

  button.scene {
    cursor: pointer;
  }

  button.scene:hover,
  .scene[aria-pressed="true"] {
    background: var(--color-selected);
  }

  .fresh,
  .scene[aria-pressed="true"] {
    border-color: var(--color-accent);
  }

  .scene:focus-visible {
    outline: var(--focus-ring-width) solid var(--color-focus);
    outline-offset: var(--border-width);
  }

  .planned {
    border-style: dashed;
  }

  .scene b,
  .scene small {
    display: block;
  }

  .scene small {
    color: var(--color-text-muted);
    font-size: var(--font-size-label);
    line-height: var(--line-height-label);
  }

  svg {
    inline-size: var(--space-4);
    block-size: var(--space-4);
    fill: none;
    stroke: currentColor;
    stroke-width: 1.8;
    stroke-linecap: round;
    stroke-linejoin: round;
  }
</style>
