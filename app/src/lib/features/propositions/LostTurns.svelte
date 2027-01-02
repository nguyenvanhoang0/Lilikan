<!-- Dải các lượt mất chỗ đứng (phiếu P-E42): chúng không có cột trong bảng. Gắn lại vào một chỗ, hoặc ẩn khỏi dải. -->
<script lang="ts">
  import { t } from "../../i18n/translate";
  import Button from "../../ui/basic/Button.svelte";
  import { turnText } from "./labels";
  import type { Board, LostTurn, PropositionView } from "./propositions";

  interface Props {
    board: Board;
    proposition: PropositionView;
    writable: boolean;
    onplace: (turn: LostTurn) => void;
    onputaway: (turnId: string, hidden: boolean) => void;
  }

  let { board, proposition, writable, onplace, onputaway }: Props = $props();

  const REASONS = ["chapter_archived", "scene_deleted", "scene_moved"];
  const id = $props.id();
  let showAway = $state(false);

  const lost = $derived(proposition.lost ?? []);
  const shown = $derived(lost.filter(({ put_away }) => !put_away));
  const away = $derived(lost.filter(({ put_away }) => put_away));
  const reason = (code: string) =>
    t(
      `propositions.lost.reason.${REASONS.includes(code) ? code : "scene_deleted"}`,
    );
</script>

{#snippet row(turn: LostTurn)}
  <li data-lost-turn={turn.turn_id}>
    <span>
      {turnText(board, proposition, turn)}
      <small>{reason(turn.code)}</small>
    </span>
    <Button
      label={t("propositions.lost.place")}
      disabled={!writable}
      onclick={() => onplace(turn)}
    />
    <Button
      label={t(`propositions.lost.${turn.put_away ? "show" : "hide"}`)}
      disabled={!writable}
      onclick={() => onputaway(turn.turn_id, !turn.put_away)}
    />
  </li>
{/snippet}

{#if lost.length > 0}
  <section
    class:quiet={shown.length === 0}
    tabindex="-1"
    aria-labelledby={id}
    data-lost
  >
    <h2 {id}>
      {shown.length > 0
        ? t("propositions.lost.title", { count: shown.length })
        : t("propositions.lost.title_away", { count: away.length })}
    </h2>
    <ul>
      {#each shown as turn (turn.turn_id)}{@render row(turn)}{/each}
      {#if showAway}
        {#each away as turn (turn.turn_id)}{@render row(turn)}{/each}
      {/if}
    </ul>
    {#if away.length > 0}
      <button
        type="button"
        aria-expanded={showAway}
        onclick={() => (showAway = !showAway)}
      >
        {t(`propositions.lost.${showAway ? "fold" : "unfold"}`, {
          count: away.length,
        })}
      </button>
    {/if}
  </section>
{/if}

<style>
  section {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: var(--space-2);
    padding: var(--space-3);
    border: var(--border-width) solid var(--color-warm);
    border-radius: var(--radius-control);
  }

  section:focus-visible {
    outline: var(--focus-ring-width) solid var(--color-focus);
    outline-offset: var(--border-width);
  }

  section.quiet {
    border-color: var(--color-line);
  }

  h2 {
    margin: 0;
    font-size: var(--font-size-secondary);
    font-weight: var(--font-weight-strong);
    line-height: var(--line-height-secondary);
  }

  ul {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
    inline-size: 100%;
    margin: 0;
    padding: 0;
    list-style: none;
  }

  ul:empty {
    display: none;
  }

  li {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-2);
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
  }

  li span {
    flex: 1;
    min-inline-size: 0;
    overflow-wrap: anywhere;
  }

  small {
    display: block;
    color: var(--color-text-muted);
    font-size: var(--font-size-label);
    line-height: var(--line-height-label);
  }

  button {
    min-block-size: var(--space-5);
    padding: 0;
    border: 0;
    background: transparent;
    color: var(--color-accent);
    font: inherit;
    font-size: var(--font-size-secondary);
    cursor: pointer;
  }

  button:focus-visible {
    outline: var(--focus-ring-width) solid var(--color-focus);
  }
</style>
