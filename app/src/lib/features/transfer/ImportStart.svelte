<!-- Bước chọn gói (phiếu P-E28): hai nút, vì một hộp của Windows không chọn được cả tệp lẫn thư mục. Thư mục vừa chọn
  không phải gói thì liệt kê các gói bên trong (phiếu P-A90, ca 14). -->
<script lang="ts">
  import { t } from "../../i18n/translate";
  import type { AppError } from "../../types/gen/AppError";
  import type { VaultImportSource } from "../../types/gen/VaultImportSource";
  import ViewStateNotice from "../../shell/ViewStateNotice.svelte";
  import Button from "../../ui/basic/Button.svelte";
  import Pane from "./Pane.svelte";
  import type { FoundPackages, MapTransferError } from "./transfer";

  interface Props {
    // Lỗi của gói vừa chọn; chọn lại là lối đi tiếp.
    error: AppError | null;
    found: FoundPackages | null;
    // Kho chỉ đọc vẫn chọn được gói để xem trước, nhưng phải biết từ đầu là chưa nhập được.
    readOnly: boolean;
    mapError: MapTransferError;
    onpick: (source: VaultImportSource) => void;
    onchoose: (path: string) => void;
    onback: () => void;
  }

  let { error, found, readOnly, mapError, onpick, onchoose, onback }: Props =
    $props();
</script>

{#if readOnly}
  <div class="notice"><ViewStateNotice state="read_only" /></div>
{/if}
<Pane title={t("transfer.import.title")}>
  {#if found && found.packages.length > 0}
    <p>{t("transfer.import.found_lead")}</p>
    <ul aria-label={t("transfer.import.found_list")}>
      {#each found.packages as entry (entry.path)}
        <li>
          <button type="button" onclick={() => onchoose(entry.path)}>
            <strong>{entry.title}</strong>
            <span>· {entry.published}</span>
            {#if entry.newer_unreadable}
              <span>{t("transfer.import.newer_unreadable")}</span>
            {/if}
          </button>
        </li>
      {/each}
    </ul>
    {#if found.other_library}
      <p>{t("transfer.import.found_other_library_too")}</p>
    {/if}
  {:else}
    <p>{t("transfer.import.lead")}</p>
    {#if found}
      <p role="status">
        {t(
          found.other_library
            ? "transfer.import.found_other_library"
            : "transfer.import.found_none",
        )}
      </p>
    {/if}
  {/if}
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

  ul {
    display: grid;
    gap: var(--space-2);
    margin: 0 0 var(--space-2);
    padding: 0;
    list-style: none;
  }

  li button {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-2);
    align-items: baseline;
    inline-size: 100%;
    min-block-size: var(--control-height);
    padding: var(--space-2) var(--space-3);
    border: var(--border-width) solid var(--color-line);
    border-radius: var(--radius-control);
    background: var(--color-paper);
    color: var(--color-text);
    font: var(--font-size-label) / var(--line-height-label) var(--font-ui);
    text-align: start;
    cursor: pointer;
  }

  li button strong {
    overflow-wrap: anywhere;
  }

  li button:hover {
    background: var(--color-selected);
  }

  li button:focus-visible {
    outline: var(--focus-ring-width) solid var(--color-focus);
    outline-offset: var(--focus-ring-width);
  }
</style>
