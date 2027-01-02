<!-- Ô Kỳ (phiếu P-F49, ca 2): lùi, tiến từng bảy ngày. Ở hôm nay thì nút tiến mờ nhưng vẫn giữ focus. -->
<script lang="ts">
  import { t } from "../../i18n/translate";
  import Button from "../../ui/basic/Button.svelte";
  import { periodRange, stepPeriod } from "./journey";
  import { periodLabel } from "./labels";

  interface Props {
    today: string;
    // Ngày cuối của kỳ, `null` là kỳ hiện tại.
    through: string | null;
    disabled: boolean;
    onchange: (through: string | null) => void;
  }

  let { today, through, disabled, onchange }: Props = $props();

  const step = (direction: -1 | 1) =>
    onchange(stepPeriod(today, through, direction));
</script>

<div class="period" role="group" aria-label={t("journey.filter.period")}>
  <span aria-hidden="true">{t("journey.filter.period")}</span>
  <Button
    iconOnly
    label={t("journey.filter.earlier")}
    {disabled}
    onclick={() => step(-1)}
  >
    {#snippet icon()}
      <svg viewBox="0 0 24 24"><path d="M15 6l-6 6 6 6" /></svg>
    {/snippet}
  </Button>
  <b aria-live="polite">{periodLabel(periodRange(today, through))}</b>
  <Button
    iconOnly
    label={t("journey.filter.later")}
    {disabled}
    atLimit={through === null}
    onclick={() => step(1)}
  >
    {#snippet icon()}
      <svg viewBox="0 0 24 24"><path d="M9 6l6 6-6 6" /></svg>
    {/snippet}
  </Button>
</div>

<style>
  .period {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    color: var(--color-text-muted);
    font-size: var(--font-size-secondary);
  }

  b {
    color: var(--color-text);
    font-weight: var(--font-weight-strong);
    font-variant-numeric: tabular-nums;
    white-space: nowrap;
  }

  svg {
    display: block;
    inline-size: var(--space-4);
    block-size: var(--space-4);
    fill: none;
    stroke: currentColor;
    stroke-width: 1.8;
    stroke-linecap: round;
    stroke-linejoin: round;
  }
</style>
