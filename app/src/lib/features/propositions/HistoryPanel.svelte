<!-- Lịch sử của một người (phiếu P-E21; A8 «Lịch sử theo người»): các lượt làm điều người đó biết đổi, kèm lý do. -->
<script lang="ts">
  import { t } from "../../i18n/translate";
  import Button from "../../ui/basic/Button.svelte";
  import { causeText, cellText, placeLabel } from "./labels";
  import type { Board, HistoryEntry, PropositionView } from "./propositions";

  interface Props {
    board: Board;
    proposition: PropositionView;
    byChapter: boolean;
    name: string;
    entries: readonly HistoryEntry[];
    onclose: () => void;
  }

  let { board, proposition, byChapter, name, entries, onclose }: Props =
    $props();

  function onkeydown(event: KeyboardEvent): void {
    if (event.key !== "Escape") return;
    event.preventDefault();
    onclose();
  }
</script>

<!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
<section
  data-history
  aria-label={t("propositions.history.title", { name })}
  {onkeydown}
>
  <header>
    <h2 tabindex="-1">{t("propositions.history.title", { name })}</h2>
    <Button label={t("propositions.history.close")} onclick={onclose} />
  </header>
  {#if entries.length === 0}
    <p>{t("propositions.history.empty")}</p>
  {:else}
    <ol>
      {#each entries as entry (entry.column.key)}
        <li>
          <b>{placeLabel(entry.column.scene, byChapter)}</b>
          <span>{cellText(proposition, entry.cell)}</span>
          <small>{causeText(board, entry)}</small>
        </li>
      {/each}
    </ol>
  {/if}
</section>

<style>
  section {
    padding: var(--space-3);
    border: var(--border-width) solid var(--color-line);
    border-radius: var(--radius-control);
    background: var(--color-bg);
  }

  header {
    display: flex;
    align-items: center;
    gap: var(--space-3);
  }

  h2 {
    flex: 1;
    margin: 0;
    font-size: var(--font-size-body);
    font-weight: var(--font-weight-strong);
    line-height: var(--line-height-body);
  }

  h2:focus-visible {
    outline: var(--focus-ring-width) solid var(--color-focus);
  }

  p {
    margin: var(--space-2) 0 0;
  }

  ol {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
    margin: var(--space-2) 0 0;
    padding: 0;
    list-style: none;
  }

  li {
    display: flex;
    flex-wrap: wrap;
    align-items: baseline;
    gap: var(--space-1) var(--space-2);
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
  }

  b {
    font-weight: var(--font-weight-strong);
  }

  small {
    color: var(--color-text-muted);
    font-size: inherit;
  }
</style>
