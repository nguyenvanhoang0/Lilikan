<!-- Thẻ hồ sơ Wiki trong bảng và ở khối «Hồ sơ chưa có tên» (phiếu P-E12; A28 `.tchip`). -->
<script lang="ts">
  import { t } from "../../i18n/translate";

  interface Props {
    title: string;
    archived?: boolean;
  }

  let { title, archived = false }: Props = $props();

  const text = $derived(
    archived ? t("translation_terms.profile.archived", { title }) : title,
  );
</script>

<span class="chip" class:archived title={text} data-profile-chip>
  <svg viewBox="0 0 24 24" aria-hidden="true">
    <path d="M12 12a3.5 3.5 0 1 0 0-7 3.5 3.5 0 0 0 0 7ZM5 20a7 7 0 0 1 14 0" />
  </svg>
  <span>{text}</span>
</span>

<style>
  .chip {
    box-sizing: border-box;
    display: inline-flex;
    align-items: center;
    gap: var(--space-1);
    max-inline-size: 100%;
    padding: 0 var(--space-2);
    border: var(--border-width) solid transparent;
    border-radius: var(--radius-pill);
    background: var(--color-selected);
    color: var(--color-text-soft);
    font-size: var(--font-size-label);
    line-height: var(--line-height-body);
  }

  .archived {
    border: var(--border-width) dashed var(--color-control-line);
    background: transparent;
    color: var(--color-text-muted);
    border-radius: var(--radius-control);
  }

  .chip span {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  /* Câu «đã lưu trữ, không vào gói» phải đọc được trọn ở cột hẹp. */
  .chip.archived span {
    white-space: normal;
  }

  svg {
    flex: none;
    inline-size: var(--space-3);
    block-size: var(--space-3);
    fill: none;
    stroke: currentColor;
    stroke-width: 1.8;
    stroke-linecap: round;
    stroke-linejoin: round;
  }
</style>
