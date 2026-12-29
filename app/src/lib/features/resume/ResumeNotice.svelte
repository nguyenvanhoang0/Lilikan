<!--
  Dải dự phòng ở nơi Viết tiếp mở tới (phiếu P-B76; A24 §5 `.ban.info`). Cùng kiểu với `ViewStateNotice`, vẽ
  riêng vì thành phần đó chỉ nói câu của mã lỗi. Nhận một ca đã tính sẵn (`resumeNotice`) và các nhãn.
-->
<script lang="ts">
  import { t } from "../../i18n/translate";
  import Button from "../../ui/basic/Button.svelte";
  import {
    inArchive,
    noticeMessage,
    type ResumeCase,
    type ResumeLabels,
  } from "./resume";

  interface Props {
    name: ResumeCase;
    labels: ResumeLabels;
    // Vắng khi chưa mở được trang Lưu trữ: không có nút.
    onarchive?: () => void;
  }

  let { name, labels, onarchive }: Props = $props();

  const message = $derived(noticeMessage(name, labels));
</script>

<div class="notice" role="status" data-resume-notice={name}>
  <svg viewBox="0 0 24 24" aria-hidden="true">
    <path d="M12 21a9 9 0 1 0 0-18 9 9 0 0 0 0 18ZM12 11v5M12 8h.01" />
  </svg>
  <span>{t(message.key, message.params)}</span>
  {#if onarchive && inArchive(name)}
    <Button label={t("resume.notice.view_archive")} onclick={onarchive} />
  {/if}
</div>

<style>
  .notice {
    display: flex;
    align-items: center;
    gap: var(--space-3);
    padding: var(--space-2) var(--space-3);
    border: var(--border-width) solid var(--color-line);
    border-radius: var(--radius-control);
    background: var(--color-paper);
    color: var(--color-text);
    font-family: var(--font-ui);
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
  }

  span {
    flex: 1;
    min-inline-size: 0;
  }

  svg {
    flex: none;
    inline-size: var(--space-4);
    block-size: var(--space-4);
    fill: none;
    stroke: var(--color-accent);
    stroke-width: 1.8;
    stroke-linecap: round;
    stroke-linejoin: round;
  }
</style>
