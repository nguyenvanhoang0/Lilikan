<!-- Trạng thái đang tải (phiếu P-B06): vòng chờ kèm chữ, báo qua vùng trạng thái lịch sự để
     trình đọc màn hình không cắt lời người viết. -->
<script lang="ts">
  import { t } from "../../i18n/translate";
  import Spinner from "./Spinner.svelte";

  interface Props {
    // Chữ đã dịch, ví dụ "Đang cập nhật chỉ mục…"; bỏ trống dùng câu chung.
    label?: string;
  }

  let { label }: Props = $props();
</script>

<div class="loading" role="status">
  <Spinner />
  <span>{label ?? t("ui.basic.loading_state.label")}</span>
</div>

<style>
  .loading {
    display: inline-flex;
    align-items: center;
    gap: var(--space-2);
    min-block-size: var(--control-height);
    font-family: var(--font-ui);
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
    color: var(--color-text-muted);
  }
</style>
