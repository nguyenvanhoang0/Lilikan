<!-- Bước chọn gói (phiếu P-E28): hai nút, vì một hộp của Windows không chọn được cả tệp lẫn thư mục. -->
<script lang="ts">
  import { t } from "../../i18n/translate";
  import type { AppError } from "../../types/gen/AppError";
  import type { VaultImportSource } from "../../types/gen/VaultImportSource";
  import ViewStateNotice from "../../shell/ViewStateNotice.svelte";
  import Button from "../../ui/basic/Button.svelte";
  import Pane from "./Pane.svelte";
  import type { MapTransferError } from "./transfer";

  interface Props {
    // Lỗi của gói vừa chọn; chọn lại là lối đi tiếp.
    error: AppError | null;
    // Kho chỉ đọc vẫn chọn được gói để xem trước, nhưng phải biết từ đầu là chưa nhập được.
    readOnly: boolean;
    mapError: MapTransferError;
    onpick: (source: VaultImportSource) => void;
    onback: () => void;
  }

  let { error, readOnly, mapError, onpick, onback }: Props = $props();
</script>

{#if readOnly}
  <div class="notice"><ViewStateNotice state="read_only" /></div>
{/if}
<Pane title={t("transfer.import.title")}>
  <p>{t("transfer.import.lead")}</p>
  {#if error}
    <p class="error" role="alert">{mapError(error).message}</p>
  {/if}
  {#snippet actions()}
    <Button label={t("settings.common.cancel")} onclick={onback} />
    <Button
      label={t("transfer.import.pick_folder")}
      onclick={() => onpick("folder")}
    />
    <Button
      variant="primary"
      label={t("transfer.import.pick_file")}
      onclick={() => onpick("zip")}
    />
  {/snippet}
</Pane>

<style>
  .notice {
    margin-block-end: var(--space-4);
  }

  .error {
    color: var(--color-error);
  }
</style>
