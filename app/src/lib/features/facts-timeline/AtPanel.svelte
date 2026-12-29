<!-- Khung Tại mốc (phiếu P-E24; A25 `.atm`, A5 `.wt-panel`): mọi trường của hồ sơ ở Chương đang xem, từng bản ghi làm căn
     cứ, biến chuyển trước và sau. -->
<script lang="ts">
  import { t } from "../../i18n/translate";
  import Button from "../../ui/basic/Button.svelte";
  import { isComposing } from "../../ui/overlay/keyboard";
  import MenuButton from "../../ui/overlay/MenuButton.svelte";
  import {
    changesOf,
    type Change,
    type FactBoard,
    type FactItem,
    type FactRow,
    type ProfileItem,
  } from "./facts";
  import {
    attributeName,
    chapterName,
    factValue,
    rangeText,
    spanAt,
    spanText,
  } from "./labels";

  interface Props {
    board: FactBoard;
    profile: ProfileItem;
    rows: readonly FactRow[];
    // Trường đang chọn; trống thì biến chuyển tính trên mọi trường.
    code: string | null;
    chapter: number;
    writable: boolean;
    onjump: (chapter: number) => void;
    onedit: (fact: FactItem) => void;
    onremove: (fact: FactItem) => void;
    onclose: () => void;
  }

  let {
    board,
    profile,
    rows,
    code,
    chapter,
    writable,
    onjump,
    onedit,
    onremove,
    onclose,
  }: Props = $props();

  const id = $props.id();
  let heading = $state<HTMLElement>();

  const changes = $derived(
    changesOf(
      rows.filter(({ attribute_code }) => !code || attribute_code === code),
    ),
  );
  const steps = $derived([
    {
      key: "previous",
      change: changes.findLast((change) => change.chapter < chapter),
    },
    { key: "next", change: changes.find((change) => change.chapter > chapter) },
  ]);

  export function focusHeading(): void {
    heading?.focus();
  }

  function changeText({ row, before, after, chapter: at }: Change): string {
    return t("facts_timeline.panel.change", {
      attribute: attributeName(board, row.attribute_code),
      before: spanText(before),
      after: spanText(after),
      chapter: chapterName(board.chapters[at]),
    });
  }

  function here(row: FactRow): Change | undefined {
    return changesOf([row]).find((change) => change.chapter === chapter);
  }

  function factsOf(row: FactRow): FactItem[] {
    return (row.states[chapter]?.fact_ids ?? []).flatMap(
      (factId) => board.facts.get(factId) ?? [],
    );
  }

  function onKeydown(event: KeyboardEvent): void {
    if (event.key !== "Escape" || isComposing(event) || event.defaultPrevented)
      return;
    event.preventDefault();
    onclose();
  }
</script>

<!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
<section aria-labelledby={id} data-at-panel onkeydown={onKeydown}>
  <header>
    <h2 {id} tabindex="-1" bind:this={heading}>
      {t("facts_timeline.panel.title", {
        profile: profile.title,
        chapter: chapterName(board.chapters[chapter]),
      })}
    </h2>
    <Button label={t("facts_timeline.panel.close")} onclick={onclose} />
  </header>
  {#each rows as row (row.attribute_code)}
    {@const name = attributeName(board, row.attribute_code)}
    {@const span = spanAt(row, chapter)}
    {@const change = here(row)}
    <div
      class="field"
      class:selected={row.attribute_code === code}
      data-field={row.attribute_code}
    >
      <h3>{name}</h3>
      <p class="state">{span ? spanText(span) : ""}</p>
      {#if change}
        <p class="note">
          {t("facts_timeline.panel.changed_here", {
            before: spanText(change.before),
            after: spanText(change.after),
          })}
        </p>
      {/if}
      <ul>
        {#each factsOf(row) as fact (fact.fact_id)}
          <li data-fact={fact.fact_id}>
            <span class="text">
              <b>{factValue(fact)}</b>
              <small>
                {t("facts_timeline.panel.fact", {
                  range: rangeText(board, fact),
                })}
              </small>
            </span>
            <MenuButton
              label={t("facts_timeline.panel.menu", {
                attribute: name,
                value: factValue(fact),
              })}
              items={[
                {
                  id: "edit",
                  label: t("facts_timeline.panel.edit"),
                  disabled: !writable,
                },
                {
                  id: "remove",
                  label: t("facts_timeline.panel.remove"),
                  disabled: !writable,
                },
              ]}
              onselect={(action: string) =>
                action === "edit" ? onedit(fact) : onremove(fact)}
              children={dots}
            />
          </li>
        {/each}
      </ul>
    </div>
  {:else}
    <p class="note">{t("facts_timeline.panel.no_facts")}</p>
  {/each}
  <div class="steps">
    {#each steps as { key, change } (key)}
      <div data-step={key}>
        <Button
          label={t(`facts_timeline.panel.${key}`)}
          disabled={!change}
          onclick={() => change && onjump(change.chapter)}
        />
        <p class="note">
          {change ? changeText(change) : t("facts_timeline.panel.no_change")}
        </p>
      </div>
    {/each}
  </div>
</section>

{#snippet dots()}
  <svg viewBox="0 0 24 24" aria-hidden="true">
    <path d="M5 12h.01M12 12h.01M19 12h.01" />
  </svg>
{/snippet}

<style>
  section {
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
    padding: var(--space-4);
    border: var(--border-width) solid var(--color-line);
    border-radius: var(--radius-panel);
    background: var(--color-paper);
  }

  header,
  li,
  .steps {
    display: flex;
    gap: var(--space-3);
  }

  header,
  li {
    align-items: center;
    justify-content: space-between;
  }

  h2,
  h3,
  p,
  ul {
    margin: 0;
    padding: 0;
  }

  h2,
  h3 {
    font-size: var(--font-size-heading);
    font-weight: var(--font-weight-strong);
    line-height: var(--line-height-heading);
  }

  h2:focus-visible {
    outline: var(--focus-ring-width) solid var(--color-focus);
  }

  h3 {
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
  }

  .field {
    padding-inline-start: var(--space-3);
    border-inline-start: calc(var(--border-width) * 3) solid var(--color-line);
  }

  .field.selected {
    border-color: var(--color-accent);
  }

  .state,
  b {
    font-weight: var(--font-weight-medium);
  }

  li {
    list-style: none;
    padding-block: var(--space-1);
  }

  .text {
    display: flex;
    flex-direction: column;
    min-inline-size: 0;
    overflow-wrap: anywhere;
  }

  small,
  .note {
    color: var(--color-text-muted);
    font-size: var(--font-size-label);
    line-height: var(--line-height-label);
  }

  .steps {
    flex-wrap: wrap;
  }

  .steps > div {
    display: flex;
    flex: 1 1 calc(var(--space-7) * 5);
    flex-direction: column;
    align-items: flex-start;
    gap: var(--space-1);
  }

  svg {
    inline-size: var(--space-4);
    block-size: var(--space-4);
    fill: none;
    stroke: currentColor;
    stroke-width: 2.4;
    stroke-linecap: round;
  }
</style>
