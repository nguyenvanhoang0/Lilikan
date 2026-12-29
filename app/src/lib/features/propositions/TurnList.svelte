<!-- Khung Lượt của mệnh đề (phiếu P-E21; `.md-lgp` của A8): mỗi lượt có công tắc, lời thoại và kết quả của lõi. -->
<script lang="ts">
  import type { Snippet } from "svelte";
  import { t } from "../../i18n/translate";
  import Switch from "../../ui/basic/Switch.svelte";
  import {
    columnName,
    implicationText,
    placeLabel,
    placeTitle,
    reactionTexts,
    statementText,
    turnText,
  } from "./labels";
  import type { Board, Column, PropositionView } from "./propositions";

  interface Props {
    board: Board;
    proposition: PropositionView;
    columns: readonly Column[];
    byChapter: boolean;
    writable: boolean;
    currentKey: string | null;
    onswitchturn: (turnId: string, on: boolean) => void;
    onremoveturn: (turnId: string) => void;
    add: Snippet;
  }

  let {
    board,
    proposition,
    columns,
    byChapter,
    writable,
    currentKey,
    onswitchturn,
    onremoveturn,
    add,
  }: Props = $props();

  const id = $props.id();
  const turns = $derived(columns.filter(({ turn }) => turn !== null));
  const on = $derived(turns.filter(({ turn }) => !turn?.hidden).length);
  // Chỉ đọc thì dải báo ở đầu trang đã nói lý do.
  const fixed = $derived(
    writable &&
      turns.some(({ key }) => !proposition.switchable.includes(key)) &&
      turns.length > 0,
  );
</script>

<section data-turns aria-labelledby={`${id}-title`}>
  <header>
    <h2 id={`${id}-title`}>{t("propositions.turn.title")}</h2>
    {@render add()}
  </header>
  <p>
    {turns.length
      ? t("propositions.turn.count", { on, total: turns.length })
      : t("propositions.turn.none")}
  </p>
  {#if fixed}
    <p id={`${id}-fixed`} data-fixed-reason>{t("propositions.turn.fixed")}</p>
  {/if}
  <ol>
    {#each turns as column, index (column.key)}
      {@const { turn } = column}
      {#if turn}
        {@const locked = !proposition.switchable.includes(turn.turn_id)}
        <li
          data-turn={turn.turn_id}
          class:off={turn.hidden}
          class:current={column.key === currentKey}
        >
          <span
            class:locked={locked || !writable}
            title={locked ? t("propositions.turn.fixed") : undefined}
          >
            <Switch
              label={t("propositions.turn.switch", { no: index + 1 })}
              hideLabel
              checked={!turn.hidden}
              disabled={!writable || locked}
              onchange={(checked: boolean) =>
                onswitchturn(turn.turn_id, checked)}
            />
          </span>
          <div class="text">
            <small
              title={column.scene ? placeTitle(column.scene, byChapter) : ""}
            >
              {placeLabel(column.scene, byChapter)} · {columnName(
                column,
                index,
              )}
            </small>
            <span>{turnText(board, proposition, turn)}</span>
            {#if turn.quote}<q>{turn.quote}</q>{/if}
            {#if turn.implication}
              <span class="implies">{implicationText(board, turn)}</span>
            {/if}
            <ul>
              {#if turn.hidden}
                <li>{t("propositions.board.off")}</li>
              {:else if !column.step}
                <li>{t("propositions.board.pending")}</li>
              {/if}
              {#each reactionTexts(board, turn) as text, at (at)}
                <li>{text}</li>
              {/each}
              {#each column.step?.statements ?? [] as statement (statement.speaker)}
                <li class="statement">{statementText(board, statement)}</li>
              {/each}
            </ul>
          </div>
          {#if proposition.removable.includes(turn.turn_id)}
            <button
              type="button"
              class="remove"
              aria-label={t("propositions.turn.remove", { no: index + 1 })}
              title={t("propositions.turn.remove", { no: index + 1 })}
              disabled={!writable}
              onclick={() => onremoveturn(turn.turn_id)}
            >
              <svg viewBox="0 0 24 24" aria-hidden="true">
                <path d="M6 6l12 12M18 6 6 18" />
              </svg>
            </button>
          {/if}
        </li>
      {/if}
    {/each}
  </ol>
</section>

<style>
  section {
    min-inline-size: 0;
    padding-inline-start: var(--space-4);
    border-inline-start: var(--border-width) solid var(--color-line);
  }

  header {
    display: flex;
    align-items: center;
    gap: var(--space-2);
  }

  h2 {
    flex: 1;
    margin: 0;
    font-size: var(--font-size-body);
    font-weight: var(--font-weight-strong);
    line-height: var(--line-height-body);
  }

  p {
    margin: var(--space-1) 0 0;
    color: var(--color-text-muted);
    font-size: var(--font-size-label);
    line-height: var(--line-height-label);
  }

  ol,
  ul {
    margin: 0;
    padding: 0;
    list-style: none;
  }

  ol {
    max-block-size: 65vh;
    margin-block-start: var(--space-2);
    overflow: auto;
  }

  [data-turn] {
    display: grid;
    grid-template-columns: auto minmax(0, 1fr) auto;
    gap: var(--space-2);
    padding: var(--space-2) var(--space-1);
    border-block-start: var(--border-width) solid var(--color-line);
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
  }

  [data-turn].current {
    background: var(--color-selected);
  }

  [data-turn].off .text {
    color: var(--color-text-muted);
  }

  .text {
    display: flex;
    flex-direction: column;
    gap: calc(var(--space-1) / 2);
    min-inline-size: 0;
    overflow-wrap: anywhere;
  }

  small,
  q,
  .implies {
    color: var(--color-text-muted);
    font-size: var(--font-size-label);
    line-height: var(--line-height-label);
  }

  /* Lời thoại đã có dấu ngoặc của nó. */
  q {
    quotes: none;
  }

  ul {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-1);
  }

  ul li {
    padding: calc(var(--space-1) / 2) var(--space-2);
    border: var(--border-width) solid var(--color-line);
    border-radius: var(--radius-control);
    font-size: var(--font-size-label);
    line-height: var(--line-height-label);
  }

  /* Công tắc chung chưa mờ khi khóa. */
  .locked {
    opacity: 0.45;
  }

  .statement {
    background: var(--color-bg);
    font-weight: var(--font-weight-medium);
  }

  .remove {
    display: grid;
    place-items: center;
    inline-size: var(--control-height);
    block-size: var(--control-height);
    padding: 0;
    border: 0;
    border-radius: var(--radius-control);
    background: transparent;
    color: var(--color-text-muted);
    cursor: pointer;
  }

  .remove:hover:not(:disabled) {
    background: var(--color-selected);
  }

  .remove:focus-visible {
    outline: var(--focus-ring-width) solid var(--color-focus);
  }

  svg {
    inline-size: var(--space-4);
    block-size: var(--space-4);
    fill: none;
    stroke: currentColor;
    stroke-width: 1.8;
    stroke-linecap: round;
  }
</style>
