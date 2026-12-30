<!-- Khung Tại mốc (phiếu P-E24, P-F68; A25 `.atm`, A5 `.wt-panel`): mọi trường của hồ sơ ở Chương đang xem, từng bản ghi
     làm căn cứ, biến chuyển trước và sau. Đứng cạnh lưới, hoặc phủ mép phải của lưới khi chỗ hẹp. -->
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
    factsAt,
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
    // Phủ lên lưới thay vì đứng cạnh.
    covers: boolean;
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
    covers,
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
    // Khung đã nằm trong vùng lưới đang thấy; cuộn trang theo tiêu đề chỉ làm lệch lưới.
    heading?.focus({ preventScroll: true });
  }

  function changeText({ row, before, after, chapter: at }: Change): string {
    return t("facts_timeline.panel.change", {
      attribute: attributeName(board, row.attribute_code),
      before: spanText(before),
      after: spanText(after),
      chapter: chapterName(board.chapters[at]),
    });
  }

  function menuLabel(attribute: string, fact: FactItem): string {
    return t("facts_timeline.panel.menu", {
      attribute,
      value: factValue(fact),
    });
  }

  function here(row: FactRow): Change | undefined {
    return changesOf([row]).find((change) => change.chapter === chapter);
  }

  function onKeydown(event: KeyboardEvent): void {
    if (event.key !== "Escape" || isComposing(event) || event.defaultPrevented)
      return;
    event.preventDefault();
    onclose();
  }
</script>

<!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
<section class:covers aria-labelledby={id} data-at-panel onkeydown={onKeydown}>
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
    {@const facts = factsAt(board, row, chapter)}
    {@const only = facts.length === 1 ? facts[0] : undefined}
    {@const state = span ? spanText(span) : ""}
    <div
      class="field"
      class:selected={row.attribute_code === code}
      data-field={row.attribute_code}
    >
      <h3>{name}</h3>
      <!-- Một bản ghi thì dòng của nó đã nói giá trị, trừ khi kết quả ở Chương này khác giá trị đã ghi. -->
      {#if !only || factValue(only) !== state}
        <p class="state">{state}</p>
      {/if}
      {#if change}
        <p class="note">
          {t("facts_timeline.panel.changed_here", {
            before: spanText(change.before),
            after: spanText(change.after),
          })}
        </p>
      {/if}
      {#if only}
        <div data-fact={only.fact_id}>
          {@render factText(only)}
          <div class="commands" role="group" aria-label={menuLabel(name, only)}>
            <Button
              label={t("facts_timeline.panel.edit_only")}
              disabled={!writable}
              onclick={() => onedit(only)}
            />
            <Button
              label={t("facts_timeline.panel.remove_only")}
              disabled={!writable}
              onclick={() => onremove(only)}
            />
          </div>
        </div>
      {/if}
      <ul>
        {#each only ? [] : facts as fact (fact.fact_id)}
          <li data-fact={fact.fact_id}>
            {@render factText(fact)}
            <MenuButton
              label={menuLabel(name, fact)}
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
          atLimit={!change}
          onclick={() => change && onjump(change.chapter)}
        />
        <p class="note">
          {change ? changeText(change) : t("facts_timeline.panel.no_change")}
        </p>
      </div>
    {/each}
  </div>
</section>

{#snippet factText(fact: FactItem)}
  <span class="text">
    <b>{factValue(fact)}</b>
    <small>
      {t("facts_timeline.panel.fact", { range: rangeText(board, fact) })}
    </small>
  </span>
{/snippet}

{#snippet dots()}
  <svg viewBox="0 0 24 24" aria-hidden="true">
    <path d="M5 12h.01M12 12h.01M19 12h.01" />
  </svg>
{/snippet}

<style>
  section {
    box-sizing: border-box;
    display: flex;
    flex-direction: column;
    flex: none;
    inline-size: min(var(--panel), 100%);
    overflow: auto;
    overflow-wrap: anywhere;
    gap: var(--space-3);
    padding: var(--space-4);
    border: var(--border-width) solid var(--color-line);
    border-radius: var(--radius-panel);
    background: var(--color-paper);
  }

  /* Lùi đúng bề rộng của mình nên lưới giữ cả bề ngang; nằm trên hàng đầu và cột tên đứng yên của lưới. */
  section.covers {
    z-index: 4;
    margin-inline-start: calc(-1 * min(var(--panel), 100%) - var(--gap));
    box-shadow: var(--shadow-overlay);
  }

  .commands {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-2);
    margin-block-start: var(--space-1);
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
