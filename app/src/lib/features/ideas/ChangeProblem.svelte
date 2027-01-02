<!-- Câu lỗi nằm ngay cạnh điều khiển vừa dùng ở cột chi tiết, kèm «Thử lại» (phiếu P-F45). -->
<script lang="ts">
  import { t } from "../../i18n/translate";
  import Button from "../../ui/basic/Button.svelte";

  interface Props {
    // Hai câu đã dịch: việc chưa làm được và lý do.
    title: string;
    problem: string;
    // Đang gửi lại: nút giữ focus.
    busy?: boolean;
    disabled?: boolean;
    onretry: () => void;
  }

  let {
    title,
    problem,
    busy = false,
    disabled = false,
    onretry,
  }: Props = $props();
</script>

<div role="alert">
  <span><b>{title}</b> {problem}</span>
  <Button label={t("ideas.live.retry")} {busy} {disabled} onclick={onretry} />
</div>

<style>
  div {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-2);
    color: var(--color-error);
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
    overflow-wrap: anywhere;
  }

  span {
    flex: 1;
    min-inline-size: calc(var(--space-8) * 2);
  }

  b {
    font-weight: var(--font-weight-strong);
  }
</style>
