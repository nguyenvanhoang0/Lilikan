<!-- Dấu trạng thái sao lưu (tách từ `SettingsPage`, phiếu P-F42). Trang trí: nơi gọi có chữ đi kèm. -->
<script lang="ts">
  import type { BackupListing } from "../../bridge/backup-commands";

  interface Props {
    state: BackupListing["state"];
    // Dấu to của thẻ: chấm nằm trong ô màu.
    large?: boolean;
  }

  let { state, large = false }: Props = $props();
</script>

<span class="mark" class:large data-state={state} aria-hidden="true">
  {#if large}<i></i>{/if}
</span>

<style>
  /* Dấu 8 px vẽ bằng viền, không bằng nền: Tương phản cao bỏ màu nền nhưng giữ viền. Chấm đặc là đã sao lưu,
     chấm rỗng là chờ (viền điều khiển) hoặc đang chạy (màu nhấn), ô vuông là lỗi. */
  .mark:not(.large),
  .mark i {
    flex: none;
    box-sizing: border-box;
    inline-size: var(--space-2);
    block-size: var(--space-2);
    border: var(--space-1) solid var(--color-accent);
    border-radius: var(--radius-pill);
  }
  .mark:not(.large)[data-state="pending"] {
    border-width: var(--selected-ring-width);
    border-color: var(--color-control-line);
  }
  .mark:not(.large)[data-state="running"] {
    border-width: var(--selected-ring-width);
  }
  .mark:not(.large)[data-state="failed"] {
    border-radius: calc(var(--space-1) / 2);
    border-color: var(--color-error);
  }
  .mark i {
    border-color: currentColor;
  }
  .mark:is([data-state="pending"], [data-state="running"]) i {
    border-width: var(--selected-ring-width);
  }
  .mark[data-state="failed"] i {
    border-radius: calc(var(--space-1) / 2);
  }
  .mark.large {
    flex: none;
    display: grid;
    place-items: center;
    inline-size: calc(var(--space-6) + var(--space-1) / 2);
    block-size: calc(var(--space-6) + var(--space-1) / 2);
    border-radius: var(--radius-pill);
    color: var(--color-on-accent);
    background: var(--color-accent);
  }

  .mark.large[data-state="pending"] {
    background: var(--color-bg);
    color: var(--color-text);
  }
  .mark.large[data-state="failed"] {
    border-radius: calc(var(--space-3) / 2);
    background: var(--color-error);
    color: var(--color-paper);
  }

  @media (forced-colors: active) {
    .mark:not(.large)[data-state="running"],
    .mark[data-state="running"] i {
      border-style: dotted;
      border-width: var(--space-1);
    }
  }
</style>
