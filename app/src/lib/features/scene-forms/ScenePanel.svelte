<!-- Cột Timeline: cảnh của Chương đang mở theo thứ tự đoạn (phiếu P-B71; A25 mục 2, T4 §3). Bấm cảnh thì nơi dùng tô
     đoạn, bấm lại thì bỏ tô; cảnh dự kiến chưa có đoạn nên không bấm được. Dải đoạn chưa thuộc cảnh nào đứng đúng
     chỗ trong danh sách (phiếu P-F14). -->
<script lang="ts">
  import { tick, type Snippet } from "svelte";
  import { t } from "../../i18n/translate";
  import type { OpId } from "../../types/gen/OpId";
  import type { ViewState } from "../../shell/view-state";
  import ViewStateNotice from "../../shell/ViewStateNotice.svelte";
  import Button from "../../ui/basic/Button.svelte";
  import LoadingState from "../../ui/basic/LoadingState.svelte";
  import { chapterLabel, passageLabel } from "./labels";
  import SceneEntry from "./SceneEntry.svelte";
  import {
    canWrite,
    columnRows,
    placedParts,
    rowPassages,
    scenesOfChapter,
    type ChapterItem,
    type ColumnRow,
    type SceneGap,
    type SceneItem,
    type WritingPlace,
  } from "./scenes";

  interface Props {
    place: WritingPlace;
    // Đọc lỗi, hay Chương không còn xem được: thay phần danh sách, đầu cột vẫn còn (phiếu P-F79).
    problem?: Snippet;
    scenes: readonly SceneItem[];
    situation: ViewState;
    // Hàng đang được tô: ID cảnh hoặc `gap_id`.
    picked: string | null;
    // Các dải đoạn chưa thuộc cảnh nào.
    gaps?: readonly SceneGap[];
    // Số đoạn của Chương; thiếu khi chưa đọc được bài.
    paragraphCount?: number;
    // Chương của khung viết, khi cột đang xem Chương khác.
    frameChapter?: ChapterItem | null;
    onback?: () => void;
    hasPrevious: boolean;
    hasNext: boolean;
    // Trang chứa cột đã có dải báo tình trạng kho thì cột không vẽ lại.
    showNotice?: boolean;
    // Dòng nhỏ đứng trước nhóm cảnh dự kiến; thiếu thì cảnh dự kiến nối liền danh sách.
    plannedLabel?: string;
    // Cảnh lập ở trang Timeline mà chưa đặt vào Quyển nào (phiếu P-F27); rỗng thì không có nhóm này.
    unallocated?: readonly SceneItem[];
    onadopt?: (scene: SceneItem) => void;
    // Đang gửi một cảnh dự kiến.
    busy?: boolean;
    onstep: (step: -1 | 1) => void;
    onpick: (key: string | null) => void;
    onaddplan: (name: string) => void;
    // Thiếu thì cảnh không có menu.
    onedit?: (scene: SceneItem) => void;
    onarchive?: (scene: SceneItem) => void;
    // Tách phần ở Chương này của cảnh «tiếp từ» thành cảnh riêng (phiếu P-K46).
    onsplit?: (scene: SceneItem) => void;
    // Tạo cảnh từ một dải; `from` là nút vừa bấm. Thiếu khi không khung nào đang sửa Chương của cột.
    oncreate?: (gap: SceneGap, from: HTMLElement) => void;
    // Cảnh dự kiến vừa thêm, đang mở ô tên.
    naming?: string | null;
    onrename?: (opId: OpId, title: string) => Promise<unknown>;
    onnamed?: () => void;
  }

  let {
    place,
    problem,
    scenes,
    situation,
    picked,
    gaps = [],
    paragraphCount,
    frameChapter = null,
    onback,
    hasPrevious,
    hasNext,
    showNotice = true,
    plannedLabel,
    unallocated = [],
    onadopt,
    busy = false,
    onstep,
    onpick,
    onaddplan,
    onedit,
    onarchive,
    onsplit,
    oncreate,
    naming = null,
    onrename,
    onnamed,
  }: Props = $props();

  const chapter = $derived(place.kind === "chapter" ? place.chapter : null);
  const shown = $derived(scenesOfChapter(scenes, chapter?.chapter_id ?? null));
  const available = $derived(place.kind !== "draft");
  const planCount = $derived(
    shown.filter((scene) => scene.passage === null).length,
  );
  const rows = $derived(columnRows(shown, gaps));
  const writable = $derived(canWrite(situation) && situation !== "off");
  const continuedCount = $derived(
    shown.filter((scene) => scene.origin !== undefined).length,
  );
  const written = $derived(shown.length - planCount - continuedCount);
  // Chưa biết Chương có mấy cảnh thì không nói số cảnh.
  const unread = $derived(situation === "loading" || problem !== undefined);
  const counts = $derived.by(() => {
    if (paragraphCount === undefined)
      return unread ? "" : t("scene_forms.panel.count", { scenes: written });
    return unread
      ? t("scene_forms.panel.paragraphs", { paragraphs: paragraphCount })
      : t("scene_forms.panel.counts", {
          scenes: written,
          paragraphs: paragraphCount,
        });
  });
  // Chương không đánh số thì tên đã đứng ở hàng đầu.
  const summary = $derived.by(() => {
    if (!chapter || chapter.chapter_no === null) return counts;
    return counts === ""
      ? chapter.title
      : t("scene_forms.panel.summary", { title: chapter.title, counts });
  });
  const marking = $derived.by(() => {
    const passages = rowPassages(picked, shown, gaps);
    if (passages.length === 0) return null;
    const marked = shown.find(({ scene_id }) => scene_id === picked);
    return t("scene_forms.panel.marking", {
      passage: passages.map(passageLabel).join(", "),
      name: marked
        ? marked.title || t("library.move.untitled")
        : t("scene_forms.panel.unbound"),
    });
  });

  const isPlanned = (row: ColumnRow | undefined) =>
    row?.kind === "scene" && row.scene.passage === null;

  const toggle = (key: string) => {
    onpick(picked === key ? null : key);
  };

  const id = $props.id();
  // Thu sẵn: cảnh ở đây chưa chắc thuộc Quyển đang viết.
  let looseOpen = $state(false);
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
    // Cảnh có thể đang ở ngoài khung nhìn; danh sách không được xê dịch.
    marked?.focus({ preventScroll: true });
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

<div class="panel" data-scene-panel>
  <div class="scroll" data-scene-scroll>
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
            <b title={chapterLabel(chapter)}>{chapterLabel(chapter)}</b>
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
          disabled={!writable || unread}
          {busy}
          onclick={() =>
            onaddplan(
              t("scene_forms.panel.plan_name", { number: planCount + 1 }),
            )}
        />
      </div>
      {#if chapter && summary}
        <p class="counts" data-scene-counts>{summary}</p>
      {/if}
      {#if chapter && frameChapter}
        <p class="message" role="status" data-scene-elsewhere>
          {t("scene_forms.panel.elsewhere", {
            viewed: chapterLabel(chapter),
            own: chapterLabel(frameChapter),
          })}
          <button type="button" class="back" onclick={() => onback?.()}>
            {t("scene_forms.panel.back")}
          </button>
        </p>
      {/if}
      {#if problem}
        {@render problem()}
      {:else if situation === "loading"}
        <LoadingState />
      {:else}
        {#if place.kind === "no_chapter"}
          <p class="message">{t("scene_forms.no_chapter")}</p>
        {:else if shown.length === 0}
          <p class="message">{t("scene_forms.panel.empty")}</p>
        {/if}
        {#if rows.length > 0}
          <ul aria-label={t("scene_forms.panel.list")} bind:this={list}>
            {#each rows as row, index (row.kind === "scene" ? row.scene.scene_id : row.gap.gap_id)}
              {#if row.kind === "gap"}
                {@const { gap } = row}
                <li
                  class="gap"
                  class:on={picked === gap.gap_id}
                  data-scene-gap={gap.gap_id}
                >
                  <button
                    type="button"
                    class="gap-mark"
                    aria-pressed={picked === gap.gap_id}
                    onclick={() => toggle(gap.gap_id)}
                  >
                    {t("scene_forms.panel.gap", {
                      passage: passageLabel(gap.passage),
                    })}
                  </button>
                  {#if oncreate}
                    <span class="gap-create">
                      <Button
                        label={t("scene_forms.panel.gap_create")}
                        icon={plus}
                        onclick={(event: MouseEvent) =>
                          oncreate(gap, event.currentTarget as HTMLElement)}
                      />
                    </span>
                  {/if}
                </li>
              {:else}
                {@const { scene } = row}
                {#if plannedLabel && scene.passage === null && !isPlanned(rows[index - 1])}
                  <li class="group" data-planned-group>{plannedLabel}</li>
                {/if}
                <SceneEntry
                  {scene}
                  picked={picked === scene.scene_id}
                  onedit={onedit && writable ? () => onedit(scene) : undefined}
                  onarchive={onarchive && writable && !scene.origin
                    ? () => onarchive(scene)
                    : undefined}
                  onsplit={onsplit &&
                  writable &&
                  scene.origin?.follows &&
                  placedParts(scene).length > 0
                    ? () => onsplit(scene)
                    : undefined}
                  naming={naming === scene.scene_id}
                  {onrename}
                  {onnamed}
                  onpick={() => toggle(scene.scene_id)}
                />
              {/if}
            {/each}
          </ul>
        {/if}
        {#if unallocated.length > 0}
          <button
            type="button"
            class="loose"
            aria-expanded={looseOpen}
            aria-controls={`${id}-loose`}
            data-unallocated
            onclick={() => (looseOpen = !looseOpen)}
          >
            <svg viewBox="0 0 24 24" aria-hidden="true">
              <path d={looseOpen ? "m5 9 7 7 7-7" : "m9 5 7 7-7 7"} />
            </svg>
            {t("scene_forms.panel.unallocated_count", {
              count: unallocated.length,
            })}
          </button>
          <ul
            id={`${id}-loose`}
            aria-label={t("scene_forms.panel.unallocated")}
            hidden={!looseOpen}
          >
            {#each unallocated as scene (scene.scene_id)}
              <SceneEntry
                {scene}
                picked={false}
                onedit={onedit && writable ? () => onedit(scene) : undefined}
                onarchive={onarchive && writable
                  ? () => onarchive(scene)
                  : undefined}
                onadopt={onadopt && writable ? () => onadopt(scene) : undefined}
                onpick={() => undefined}
              />
            {/each}
          </ul>
        {/if}
      {/if}
    {/if}
  </div>
  <!-- Chỗ chừa sẵn: có tô hay không thì vùng cuộn vẫn cao như nhau, nên bấm lần hai trúng đúng thứ vừa bấm. -->
  {#if available && !unread && rows.length > 0}
    <div class="marking" data-scene-marking-space>
      {#if marking}
        <div data-scene-marking>
          <span title={marking}>{marking}</span>
          <Button
            label={t("scene_forms.panel.clear")}
            onclick={() => void clear()}
          />
        </div>
      {/if}
    </div>
  {/if}
</div>

<style>
  .panel {
    box-sizing: border-box;
    display: flex;
    flex-direction: column;
    block-size: 100%;
    inline-size: 100%;
    font-family: var(--font-ui);
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
    color: var(--color-text);
  }

  /* Lề âm chừa chỗ cho vòng focus, vì vùng cuộn cắt phần tràn ra ngoài. */
  .scroll {
    box-sizing: border-box;
    display: flex;
    flex: 1 1 auto;
    flex-direction: column;
    gap: var(--space-2);
    min-block-size: 0;
    margin: calc(-1 * var(--space-1)) calc(-1 * var(--space-4)) 0;
    padding: var(--space-1) var(--space-4);
    overflow: auto;
  }

  .scroll > :global(*) {
    flex: none;
  }

  .head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-1);
  }

  /* `.btn.xs` của bản sao: cao 26 px, chữ 12 px, biểu tượng 14 px, để đầu cột vừa một hàng ở 280 px. */
  .head :global(button),
  .gap-create :global(button) {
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

  .gap-create {
    max-inline-size: 100%;
  }

  .head svg,
  .gap-create svg {
    inline-size: calc(var(--space-3) + var(--space-1) / 2);
    block-size: calc(var(--space-3) + var(--space-1) / 2);
  }

  .head > :global(button) {
    flex: none;
  }

  .steps {
    display: flex;
    min-inline-size: 0;
    align-items: center;
    gap: var(--space-1);
  }

  /* Tên Chương không đánh số có thể dài: cắt để đầu cột luôn một hàng. */
  b {
    min-inline-size: 0;
    overflow: hidden;
    font-weight: var(--font-weight-strong);
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .counts {
    margin: 0;
    color: var(--color-text-muted);
    font-size: var(--font-size-label);
    line-height: var(--line-height-label);
    overflow-wrap: anywhere;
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

  ul[hidden] {
    display: none;
  }

  .loose {
    display: flex;
    align-items: center;
    gap: var(--space-1);
    min-block-size: var(--control-height);
    padding: 0;
    border: 0;
    background: transparent;
    color: var(--color-text-muted);
    font: inherit;
    font-size: var(--font-size-label);
    line-height: var(--line-height-label);
    text-align: start;
    cursor: pointer;
  }

  .loose:hover {
    color: var(--color-text);
  }

  .loose svg {
    inline-size: calc(var(--space-3) + var(--space-1) / 2);
    block-size: calc(var(--space-3) + var(--space-1) / 2);
  }

  .loose:focus-visible {
    outline: var(--focus-ring-width) solid var(--color-focus);
  }

  .group {
    color: var(--color-text-muted);
    font-size: var(--font-size-label);
    line-height: var(--line-height-label);
  }

  .gap {
    box-sizing: border-box;
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: var(--space-1);
    padding: var(--space-2) var(--space-3);
    border: var(--border-width) dashed var(--color-warning);
    border-radius: var(--radius-control);
  }

  .gap.on {
    background: var(--color-selected);
  }

  .gap-mark {
    min-block-size: var(--space-5);
    padding: 0;
    border: 0;
    background: transparent;
    color: inherit;
    font: inherit;
    text-align: start;
    cursor: pointer;
  }

  .gap-mark:hover {
    text-decoration: underline;
  }

  .gap-mark:focus-visible,
  .back:focus-visible {
    outline: var(--focus-ring-width) solid var(--color-focus);
    outline-offset: var(--border-width);
  }

  .back {
    padding: 0;
    border: 0;
    background: transparent;
    color: var(--color-accent);
    font: inherit;
    cursor: pointer;
  }

  /* Cao cố định, đủ hai dòng chữ nhỏ. Trong cửa sổ lớn thì hộp thoại cuộn, nên thanh dính ở đáy hộp. */
  .marking {
    position: sticky;
    inset-block-end: 0;
    flex: none;
    box-sizing: content-box;
    block-size: max(var(--control-height), calc(2 * var(--line-height-label)));
    padding-block-start: var(--space-2);
    background: var(--color-bg);
  }

  .marking > div {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-2);
    block-size: 100%;
  }

  .marking span {
    display: -webkit-box;
    min-inline-size: 0;
    overflow: hidden;
    font-size: var(--font-size-label);
    line-height: var(--line-height-label);
    overflow-wrap: anywhere;
    -webkit-box-orient: vertical;
    -webkit-line-clamp: 2;
    line-clamp: 2;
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
