<!-- Bảng mục trùng ID nhưng khác nội dung (phiếu P-B85; B4 `.irow`): cuộn trong bảng, đầu bảng đứng yên. -->
<script lang="ts">
  import { t } from "../../i18n/translate";
  import SegmentedControl from "../../ui/basic/SegmentedControl.svelte";
  import { itemDifference, itemImpact, itemKind } from "./labels";
  import {
    choiceOf,
    choicesFor,
    shownChoices,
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
      <div role="cell">
        {itemDifference(item)}
        {#if itemImpact(item)}
          <small>{itemImpact(item)}</small>
        {/if}
      </div>
      <div role="cell">
        <SegmentedControl
          label={t("transfer.import.choice_label", { title: item.title })}
          options={shownChoices(item).map((value) => ({
            value,
            label: t(`transfer.choice.${value}`),
            disabled: !choicesFor(item).includes(value),
          }))}
          value={choiceOf(item, choices)}
          onchange={(choice: ImportChoice) => onchoose(item, choice)}
        />
        {#each new Set( [...item.kept, item.take_blocked, item.copy_blocked] ) as reason (reason)}
          {#if reason}<small class="reason">{reason}</small>{/if}
        {/each}
      </div>
    </div>
  {/each}
</div>

<style>
  .table {
    /* Cao bằng đầu bảng dính: Tab ngược không đưa ô đang chọn xuống dưới nó. */
    --head-height: calc(
      var(--line-height-label) + 2 * var(--space-2) + var(--border-width)
    );

    overflow: auto;
    scroll-padding-block-start: var(--head-height);
    max-block-size: 50vh;
    margin-block: var(--space-2) var(--space-3);
  }

  /* Cột chọn 330 px theo canvas: đủ một hàng cho ba lựa chọn khi phông rộng hơn. */
  .row {
    display: grid;
    grid-template-columns:
      minmax(0, 1.2fr) minmax(0, 1.2fr)
      330px;
    gap: var(--space-3);
    align-items: center;
    padding: var(--space-2) var(--space-1);
    border-block-end: var(--border-width) solid var(--color-line);
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
  }

  /* Gói có thể lệch hàng trăm mục: hàng ngoài khung nhìn chưa phải vẽ. */
  .row:not(.head) {
    content-visibility: auto;
    contain-intrinsic-block-size: auto calc(var(--space-7) + var(--space-3));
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

  .reason {
    margin-block-start: var(--space-1);
  }

  /* Cửa sổ hẹp: mỗi mục thành ba dòng, bỏ hàng đầu bảng vì không còn cột. */
  @media (width < 840px) {
    .table {
      scroll-padding-block-start: 0;
    }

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
