<!-- Ô bìa đầu trang Truyện và Quyển (phiếu P-B58): có ảnh thì mở khung xem, chưa có thì mở thẳng hộp đổi.
     Trước và sau khi bỏ ảnh vẫn là một nút, nên khung xem đóng lại trả focus về đúng ô này. -->
<script lang="ts">
  import { appCommands } from "../../bridge/app-commands";
  import { newOpId } from "../../bridge/commands";
  import { t } from "../../i18n/translate";
  import type { CoverChange } from "../../types/gen/CoverChange";
  import type { OpId } from "../../types/gen/OpId";
  import type { StoryId } from "../../types/gen/StoryId";
  import Button from "../../ui/basic/Button.svelte";
  import ErrorState from "../../ui/basic/ErrorState.svelte";
  import ImageViewer from "../../ui/overlay/ImageViewer.svelte";
  import type { CoverTarget } from "./cover-target";
  import CoverDialog from "./CoverDialog.svelte";
  import type { LibraryAdapter } from "./library-adapter";
  import { coverMemory } from "./cover-memory";
  import StoredImage from "./StoredImage.svelte";

  interface Props {
    library: LibraryAdapter;
    storyId: StoryId;
    target: CoverTarget;
    assetId: string | null;
    // Ghi bìa mới rồi cập nhật `assetId`; lỗi thì bìa cũ giữ nguyên.
    onchange: (opId: OpId, cover: CoverChange) => Promise<void>;
    // Kho chỉ đọc: vẫn xem được ảnh, không đổi được.
    readOnly: boolean;
  }

  let { library, storyId, target, assetId, onchange, readOnly }: Props =
    $props();

  let viewing = $state(false);
  let changing = $state(false);
  let clearing = $state(false);
  let clearError = $state<unknown>(null);
  // Bỏ bìa gửi lại cùng `op_id` tới khi có kết quả; bìa đã đổi thì là thao tác khác.
  let clearOp: { assetId: string | null; opId: OpId } | null = null;

  const read = (id: string) => library.readImage(id);
  const covers = coverMemory(appCommands());

  function activate(): void {
    clearError = null;
    if (assetId === null) changing = true;
    else viewing = true;
  }

  async function clear(): Promise<void> {
    if (clearing) return;
    clearing = true;
    clearError = null;
    if (clearOp?.assetId !== assetId) clearOp = { assetId, opId: newOpId() };
    try {
      await onchange(clearOp.opId, "clear");
      clearOp = null;
      viewing = false;
    } catch (received) {
      clearError = received;
    } finally {
      clearing = false;
    }
  }
</script>

{#if assetId === null && readOnly}
  <span class="cover placeholder" aria-hidden="true"></span>
{:else}
  <button
    type="button"
    class="cover placeholder"
    aria-haspopup="dialog"
    aria-label={assetId === null ? undefined : t("library.cover.view")}
    onclick={activate}
  >
    {#if assetId === null}
      {t("library.cover.add")}
    {:else}
      <StoredImage {assetId} {read} {covers} />
      <span class="zoom" aria-hidden="true">
        <svg viewBox="0 0 24 24">
          <circle cx="10.5" cy="10.5" r="6.5" />
          <path d="M15.5 15.5 21 21M10.5 7.5v6M7.5 10.5h6" />
        </svg>
      </span>
    {/if}
  </button>
{/if}

<ImageViewer
  bind:open={viewing}
  label={t("library.cover.viewer")}
  busy={clearing}
>
  <StoredImage
    {assetId}
    {read}
    {covers}
    fit="contain"
    alt={t("library.cover.image")}
  >
    <span class="missing"></span>
  </StoredImage>
  {#snippet actions()}
    {#if !readOnly}
      <Button
        label={t("library.cover.change")}
        disabled={clearing}
        onclick={() => (changing = true)}
      />
      <Button
        label={t("library.cover.clear")}
        busy={clearing}
        onclick={() => void clear()}
      />
    {/if}
    {#if clearError !== null}
      <ErrorState error={clearError} />
    {/if}
  {/snippet}
</ImageViewer>

<CoverDialog
  bind:open={changing}
  {library}
  {storyId}
  {target}
  {assetId}
  onsave={(opId: OpId, asset_id: string) =>
    onchange(opId, { set: { asset_id } })}
/>

<style>
  .cover {
    position: relative;
    display: block;
    flex: none;
    box-sizing: border-box;
    inline-size: calc(var(--space-8) * 3);
    aspect-ratio: 2 / 3;
    padding: var(--space-3);
    background: var(--color-selected);
    color: var(--color-text);
    border: 0;
    border-radius: var(--radius-control);
    font: inherit;
  }

  button.cover {
    cursor: pointer;
  }

  .cover:focus-visible {
    outline: var(--focus-ring-width) solid var(--color-focus);
    outline-offset: var(--focus-ring-width);
  }

  .zoom {
    position: absolute;
    inset-block-end: var(--space-2);
    inset-inline-end: var(--space-2);
    display: flex;
    align-items: center;
    justify-content: center;
    inline-size: var(--control-height);
    block-size: var(--control-height);
    background: var(--color-paper);
    color: var(--color-text);
    border-radius: var(--radius-control);
    opacity: 0;
  }

  .cover:hover .zoom,
  .cover:focus-visible .zoom {
    opacity: 1;
  }

  svg {
    inline-size: var(--space-5);
    fill: none;
    stroke: currentColor;
    stroke-width: 2;
    stroke-linecap: round;
  }

  /* Ảnh không đọc được: bìa mặc định trong khung xem. */
  .missing {
    position: absolute;
    inset: 0;
    margin: auto;
    max-block-size: 100%;
    aspect-ratio: 2 / 3;
    inline-size: min(100%, calc(var(--space-8) * 3));
    background: var(--color-selected);
    border-radius: var(--radius-control);
  }

  @media (forced-colors: active) {
    button.cover {
      border: var(--border-width) solid ButtonText;
    }
  }
</style>
