<!-- Hộp gỡ quan hệ (phiếu P-E37): nêu cả hai chiều và thái độ giữa hai hồ sơ, tác giả chọn từng thái độ gỡ kèm. -->
<script lang="ts">
  import { SvelteSet } from "svelte/reactivity";
  import { t } from "../../i18n/translate";
  import Button from "../../ui/basic/Button.svelte";
  import Checkbox from "../../ui/basic/Checkbox.svelte";
  import Dialog from "../../ui/overlay/Dialog.svelte";
  import { inverseSentence, sentence } from "./labels";
  import {
    attitudesBetween,
    type Relation,
    type RelationBoard,
  } from "./relations";

  interface Props {
    open: boolean;
    board: RelationBoard;
    relation: Relation;
    onremove: (attitudeIds: readonly string[]) => void;
  }

  let { open = $bindable(), board, relation, onremove }: Props = $props();

  const picked = new SvelteSet<string>();
  const attitudes = $derived(attitudesBetween(board, relation));
  const inverse = $derived(inverseSentence(board, relation));
</script>

<Dialog bind:open size="confirm" title={t("relations.remove.title")}>
  <div class="body">
    <ul data-directions>
      <li>{sentence(board, relation)}</li>
      {#if inverse}<li>{inverse}</li>{/if}
    </ul>
    {#if attitudes.length > 0}
      <fieldset>
        <legend>{t("relations.remove.attitudes")}</legend>
        {#each attitudes as item (item.relation_id)}
          <Checkbox
            label={sentence(board, item)}
            checked={picked.has(item.relation_id)}
            onchange={(checked: boolean) => {
              if (checked) picked.add(item.relation_id);
              else picked.delete(item.relation_id);
            }}
          />
        {/each}
      </fieldset>
    {/if}
    <p>{t("relations.remove.hint")}</p>
  </div>
  {#snippet footer()}
    <Button
      label={t("relations.dialog.cancel")}
      onclick={() => (open = false)}
    />
    <Button
      label={t("relations.remove.confirm")}
      variant="primary"
      onclick={() => onremove([...picked])}
    />
  {/snippet}
</Dialog>

<style>
  .body,
  fieldset {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
  }

  ul,
  p,
  fieldset {
    margin: 0;
  }

  ul {
    padding-inline-start: var(--space-4);
  }

  fieldset {
    padding: 0;
    border: 0;
  }

  legend {
    margin-block-end: var(--space-2);
    padding: 0;
  }

  p {
    color: var(--color-text-muted);
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
  }
</style>
