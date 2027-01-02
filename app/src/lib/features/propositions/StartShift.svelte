<!-- Chọn «Trước truyện» cho lượt của câu hỏi bắt đầu muộn hơn (phiếu P-E51): hỏi trước khi chuyển chỗ bắt đầu về đó. -->
<script lang="ts">
  import { t } from "../../i18n/translate";
  import Button from "../../ui/basic/Button.svelte";

  interface Props {
    // Timeline tắt mà câu hỏi bắt đầu ở một cảnh: chuyển đi thì không trả về được.
    held: boolean;
    agreed: boolean;
    onagree: () => void;
    onkeep: () => void;
  }

  let { held, agreed, onagree, onkeep }: Props = $props();
  const id = $props.id();
</script>

{#if held}
  <p role="status" data-start-held>{t("propositions.start_shift.held")}</p>
{:else if agreed}
  <p role="status" data-start-agreed>{t("propositions.start_shift.agreed")}</p>
{:else}
  <div class="ask" role="group" aria-labelledby={id} data-start-ask>
    <p {id} role="status">{t("propositions.start_shift.ask")}</p>
    <Button label={t("propositions.start_shift.yes")} onclick={onagree} />
    <Button label={t("propositions.start_shift.no")} onclick={onkeep} />
  </div>
{/if}

<style>
  .ask {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-2);
  }

  p {
    margin: 0;
    color: var(--color-text-muted);
    font-size: var(--font-size-label);
    line-height: var(--line-height-label);
  }

  .ask p {
    color: inherit;
  }
</style>
