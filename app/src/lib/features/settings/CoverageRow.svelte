<!-- Một hàng của bảng độ phủ sao lưu; không có nội dung thì là hàng tiêu đề (phiếu P-F42). Bảng thật và khung chờ dùng
     chung hàng này nên cao bằng nhau. -->
<script lang="ts">
  import type { Snippet } from "svelte";
  import { t } from "../../i18n/translate";

  interface Props {
    children?: Snippet;
  }

  let { children }: Props = $props();
</script>

<div class="row" class:header={!children} role="row">
  {#if children}
    {@render children()}
  {:else}
    <span role="columnheader">{t("settings.backup.scope")}</span>
    <span role="columnheader">{t("settings.backup.latest")}</span>
    <span role="columnheader">{t("settings.backup.state")}</span>
    <span role="columnheader" aria-label={t("settings.backup.actions")}></span>
  {/if}
</div>

<style>
  .row {
    display: grid;
    grid-template-columns:
      minmax(0, 1fr) minmax(
        0,
        calc(2 * var(--space-8) + var(--space-7) + var(--space-2))
      )
      minmax(0, calc(2 * var(--space-8) + var(--space-5) + var(--space-1) / 2))
      minmax(
        0,
        calc(
          var(--space-8) + var(--space-7) + var(--space-2) + var(--space-1) / 2
        )
      );
    box-sizing: border-box;
    align-items: center;
    gap: var(--space-3);
    min-block-size: calc(var(--space-6) + var(--space-3));
    padding: var(--space-1) var(--space-1) var(--space-1)
      calc(var(--space-3) + var(--space-1) / 2);
    border-block-end: var(--border-width) solid var(--color-line);
    font-size: var(--font-size-secondary);
    overflow-wrap: anywhere;
  }

  .header {
    font-size: var(--font-size-label);
    line-height: var(--line-height-label);
    min-block-size: calc(var(--space-6) - var(--space-1) / 2);
    color: var(--color-text-muted);
    font-weight: var(--font-weight-strong);
  }

  /* Cột nút rộng cố định: mỗi hàng là một lưới riêng, `auto` thì hàng tiêu đề (ô trống) lệch hàng dữ liệu. */
  @container (width < 1080px) {
    .row {
      grid-template-columns:
        minmax(0, 1.2fr) minmax(0, 1fr) minmax(0, 1fr)
        calc(2 * var(--space-8) + var(--space-2));
    }
  }
  @container (width < 540px) {
    .row {
      grid-template-columns: repeat(2, minmax(0, 1fr));
    }
    .header {
      padding-block: var(--space-2);
    }
  }
</style>
