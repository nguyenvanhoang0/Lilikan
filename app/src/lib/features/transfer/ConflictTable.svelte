<!-- Bảng mục trùng ID nhưng khác nội dung (phiếu P-B85; B4 `.irow`): cuộn trong bảng, đầu bảng đứng yên. -->
<script lang="ts">
  import { t } from "../../i18n/translate";
  import SegmentedControl from "../../ui/basic/SegmentedControl.svelte";
  import { itemDifference, itemKind } from "./labels";
  import {
    choiceOf,
    choicesFor,
    type Choices,
    type ImportChoice,
    type ImportItem,
  } from "./transfer";

  interface Props {
    items: readonly ImportItem[];
    choices: Choices;
    onchoose: (item: ImportItem, choice: ImportChoice) => void;
  }

  let { items, choices, onchoose }: Props = $props();
</script>

<div class="table" role="table" aria-label={t("transfer.import.table")}>
  <div class="row head" role="row">
    <span role="columnheader">{t("transfer.import.column.item")}</span>
    <span role="columnheader">{t("transfer.import.column.difference")}</span>
    <span role="columnheader">{t("transfer.import.column.choice")}</span>
  </div>
  {#each items as item (item.id)}
    <div class="row" role="row">
      <div role="cell">
        <strong>{item.title}</strong>
        <small>{itemKind(item)}</small>
      </div>
      <div role="cell">{itemDifference(item)}</div>
      <div role="cell">
        <SegmentedControl
          label={t("transfer.import.choice_label", { title: item.title })}
          options={choicesFor(item).map((value) => ({
            value,
            label: t(`transfer.choice.${value}`),
          }))}
          value={choiceOf(item, choices)}
          onchange={(choice: ImportChoice) => onchoose(item, choice)}
        />
      </div>
    </div>
  {/each}
</div>

<style>
  .table {
    overflow: auto;
    max-block-size: 50vh;
    margin-block: var(--space-2) var(--space-3);
  }

  /* Cột chọn 288 px để ba lựa chọn nằm một hàng (bản sao 230 px, xuống dòng). */
  .row {
    display: grid;
    grid-template-columns:
      minmax(0, 1.3fr) minmax(0, 1.6fr)
      calc(var(--space-8) * 4);
    gap: var(--space-3);
    align-items: center;
    padding: var(--space-2) var(--space-1);
    border-block-end: var(--border-width) solid var(--color-line);
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
  }

  .row > * {
    min-inline-size: 0;
    overflow-wrap: anywhere;
  }

  .head {
    position: sticky;
    z-index: 1;
    inset-block-start: 0;
    background: var(--color-paper);
    color: var(--color-text-muted);
    font-size: var(--font-size-label);
    font-weight: var(--font-weight-strong);
    line-height: var(--line-height-label);
  }

  strong,
  small {
    display: block;
  }

  strong {
    font-weight: var(--font-weight-strong);
  }

  small {
    color: var(--color-text-muted);
    font-size: var(--font-size-label);
    line-height: var(--line-height-label);
  }

  /* Cửa sổ hẹp: mỗi mục thành ba dòng, bỏ hàng đầu bảng vì không còn cột. */
  @media (width < 840px) {
    .row:not(.head) {
      grid-template-columns: minmax(0, 1fr);
      gap: var(--space-1);
    }

    .head {
      position: absolute;
      overflow: hidden;
      inline-size: var(--border-width);
      block-size: var(--border-width);
      padding: 0;
      clip-path: inset(50%);
    }
  }
</style>
