<!-- Khối «số trước → số sau» ở bước xem trước (phiếu P-B79; A21 `.diff`). -->
<script lang="ts">
  import { t } from "../../i18n/translate";
  import { chapterLabel, keptText } from "./labels";
  import type { MovePlan, NumberChange } from "./renumber";
  import { isPublished } from "./stages";
  import type { ChapterKind } from "./structure";

  interface Props {
    plan: MovePlan;
    kinds: readonly ChapterKind[];
    progressRead: boolean;
    readerMarksRead: boolean;
    // Chương được dời có cảnh.
    scenesFollow?: boolean;
    // Nơi đến, đã qua t(). Thứ tự kể không có dòng này: mọi Chương đổi số hiện ngay dưới «Đổi».
    destination?: string;
  }

  let {
    plan,
    kinds,
    progressRead,
    readerMarksRead,
    scenesFollow = false,
    destination,
  }: Props = $props();

  let expanded = $state(false);

  const changes = $derived([...plan.moved, ...plan.shifted]);
  // Màn chưa đọc mốc «độc giả biết» thì chỉ nói «Giữ» khi thật có Chương đã đăng đổi số.
  const showKept = $derived(
    progressRead &&
      (readerMarksRead ||
        changes.some(
          (item) => item.from !== item.to && isPublished(item.chapter),
        )),
  );
  const review = $derived(
    changes
      .filter(({ from, to }) => from !== to)
      .reduce((sum, { chapter }) => sum + chapter.reader_marks, 0),
  );
</script>

{#snippet row({ chapter, from, to }: NumberChange, strong: boolean)}
  <li>
    <span class="name" class:strong>{chapter.title}</span>
    <span class="number">
      {t("structure.preview.from", {
        from: strong ? chapterLabel(kinds, chapter, from) : (from ?? ""),
      })}
      <b>{to ?? chapterLabel(kinds, chapter, to)}</b>
    </span>
  </li>
{/snippet}

<div class="diff">
  {#if destination}
    <p class="place">
      <span>{t("structure.dialog.place")}</span>
      <b>{destination}</b>
    </p>
  {:else}
    <p class="place"><b>{t("structure.preview.changes")}</b></p>
  {/if}
  <ul class="scroll">
    {#each plan.moved as change (change.chapter.chapter_id)}
      {@render row(change, true)}
    {/each}
    {#if !destination}
      {#each plan.shifted as change (change.chapter.chapter_id)}
        {@render row(change, true)}
      {/each}
    {/if}
  </ul>
  {#if destination && plan.shifted.length === 0}
    <p class="muted">{t("structure.preview.shifted_none")}</p>
  {:else if destination}
    <button
      type="button"
      aria-expanded={expanded}
      onclick={() => (expanded = !expanded)}
    >
      <span class="caret" class:expanded aria-hidden="true"></span>
      {t("structure.preview.shifted", { count: plan.shifted.length })}
    </button>
    {#if expanded}
      <ul class="scroll" data-shifted>
        {#each plan.shifted as change (change.chapter.chapter_id)}
          {@render row(change, false)}
        {/each}
      </ul>
    {/if}
  {/if}
  {#if showKept}
    <p class="muted">
      {keptText(kinds, changes, destination ? "keep" : "keep_order")}
    </p>
  {/if}
  {#if readerMarksRead || scenesFollow}
    <p class="muted">
      {#if readerMarksRead}
        {review > 0
          ? t("structure.preview.review", { count: review })
          : t("structure.preview.review_none")}
      {/if}
      {#if scenesFollow}{t("structure.preview.scenes")}{/if}
    </p>
  {/if}
</div>

<style>
  .diff {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
    padding: var(--space-3);
    border-radius: var(--radius-control);
    background: var(--color-bg);
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
  }

  p,
  ul {
    margin: 0;
    padding: 0;
  }

  b,
  .strong {
    font-weight: var(--font-weight-strong);
  }

  .place {
    display: flex;
    gap: var(--space-2);
    overflow-wrap: anywhere;
  }

  .place span,
  .muted {
    color: var(--color-text-muted);
  }

  /* Danh sách dài cuộn trong hộp (A21 `.scl`, 130 px), nên hai nút luôn thấy. */
  .scroll {
    max-block-size: calc(var(--space-6) * 4);
    overflow: auto;
    list-style: none;
  }

  li {
    display: flex;
    gap: var(--space-3);
    padding-block: var(--space-1);
  }

  .name {
    flex: 1;
    min-inline-size: 0;
    overflow-wrap: anywhere;
  }

  .number {
    flex: none;
    padding-inline-end: var(--space-2);
    font-variant-numeric: tabular-nums;
  }

  .number b {
    color: var(--color-accent);
  }

  button {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    min-block-size: var(--space-5);
    padding: 0;
    border: 0;
    background: transparent;
    color: var(--color-accent);
    font: inherit;
    font-weight: var(--font-weight-strong);
    text-align: start;
    cursor: pointer;
  }

  button:focus-visible,
  .scroll:focus-visible {
    outline: var(--focus-ring-width) solid var(--color-focus);
  }

  .caret {
    inline-size: var(--space-1);
    block-size: var(--space-1);
    margin-inline: var(--space-1);
    border-block-end: var(--focus-ring-width) solid currentColor;
    border-inline-end: var(--focus-ring-width) solid currentColor;
    transform: rotate(-45deg);
  }

  .caret.expanded {
    transform: rotate(45deg);
  }
</style>
