<!-- Bước chọn gói (phiếu P-E28): hai nút, vì một hộp của Windows không chọn được cả tệp lẫn thư mục. -->
<script lang="ts">
  import { t } from "../../i18n/translate";
  import type { AppError } from "../../types/gen/AppError";
  import type { VaultImportSource } from "../../types/gen/VaultImportSource";
  import Button from "../../ui/basic/Button.svelte";
  import Pane from "./Pane.svelte";
  import type { MapTransferError } from "./transfer";

  interface Props {
    // Lỗi của gói vừa chọn; chọn lại là lối đi tiếp.
    error: AppError | null;
    mapError: MapTransferError;
    onpick: (source: VaultImportSource) => void;
    onback: () => void;
  }

  let { error, mapError, onpick, onback }: Props = $props();
</script>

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
  .error {
    color: var(--color-error);
  }
</style>
