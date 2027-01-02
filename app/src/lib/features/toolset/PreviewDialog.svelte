<!-- Hộp xem trước một thay đổi của bộ công cụ (phiếu P-B84; A22 mục 1 `.diff`): các dòng Bật, Tắt, Đổi, Giữ. -->
<script lang="ts">
  import { untrack } from "svelte";
  import { t } from "../../i18n/translate";
  import Button from "../../ui/basic/Button.svelte";
  import ErrorState from "../../ui/basic/ErrorState.svelte";
  import LoadingState from "../../ui/basic/LoadingState.svelte";
  import Checkbox from "../../ui/basic/Checkbox.svelte";
  import Dialog from "../../ui/overlay/Dialog.svelte";
  import type { LineLabel } from "./labels";

  interface Props {
    open: boolean;
    title: string;
    scopeName: string;
    lines: readonly { readonly label: LineLabel; readonly text: string }[];
    // Phần được chọn mà bản này chưa có, đã thành câu.
    waiting?: string;
    // Gói mang Hành trình viết theo mà Thư viện đang tắt: dòng đánh dấu để bật kèm. `null` là không có dòng đó.
    journey?: boolean | null;
    onjourney?: (on: boolean) => void;
    // Đang tắt Hành trình viết: app vẫn ghi nhật ký, chỗ tắt ghi ở nơi khác (phiếu P-F51, phần 2 ca 4).
    stillRecording?: boolean;
    // Không công cụ nào đổi.
    unchanged: boolean;
    // Đang chờ lõi tính tác động.
    loading: boolean;
    // Lỗi của lượt xem trước, hoặc của lượt áp gần nhất.
    failure: unknown;
    // Đã có tác động để áp.
    ready: boolean;
    // Cấu hình đã đổi ở nơi khác: phải tải lại rồi mới áp được.
    stale: boolean;
    applying: boolean;
    onreload: () => void;
    onapply: () => void;
    oncancel: () => void;
  }

  let {
    open = $bindable(),
    title,
    scopeName,
    lines,
    waiting,
    journey = null,
    onjourney,
    stillRecording = false,
    unchanged,
    loading,
    failure,
    ready,
    stale,
    applying,
    onreload,
    onapply,
    oncancel,
  }: Props = $props();

  let body = $state<HTMLElement>();
  let staleBand = $state<HTMLElement>();

  // Nút «Áp» mờ đi ngay lúc đang giữ focus: đưa focus tới việc phải làm.
  $effect(() => {
    if (stale)
      untrack(() => staleBand)
        ?.querySelector("button")
        ?.focus();
  });

  // Nút «Tải lại», «Thử lại» biến mất sau khi bấm: đưa focus về phần xem trước để đọc lại tác động.
  function reload(): void {
    onreload();
    body?.focus();
  }

  function cancel(): void {
    open = false;
    oncancel();
  }
</script>

<Dialog bind:open {title} size="preview" busy={applying} {oncancel}>
  <div class="content" tabindex="-1" bind:this={body} data-preview>
    <p class="crumb">{t("toolset.preview.scope", { scope: scopeName })}</p>
    {#if stale}
      <div class="stale" role="alert" bind:this={staleBand}>
        <span>{t("toolset.preview.stale")}</span>
        <Button label={t("toolset.preview.reload")} onclick={reload} />
      </div>
    {/if}
    {#if failure !== null}
      <ErrorState error={failure} onretry={ready ? undefined : reload} />
    {/if}
    {#if loading}
      <LoadingState />
    {/if}
    {#if unchanged}
      <p>{t("toolset.preview.unchanged")}</p>
    {/if}
    {#if lines.length > 0}
      <dl>
        {#each lines as { label, text }, index (index)}
          <div data-line={label}>
            <dt class={label}>{t(`toolset.preview.${label}`)}</dt>
            <dd>{text}</dd>
          </div>
        {/each}
      </dl>
    {/if}
    {#if waiting}<p data-waiting>{waiting}</p>{/if}
    {#if journey !== null}
      <Checkbox
        label={t("toolset.preview.journey")}
        checked={journey}
        disabled={applying}
        onchange={onjourney}
      />
    {/if}
    {#if stillRecording}
      <p>
        {t("toolset.preview.still_recording")}
        <a href="#/settings/data">
          {t("toolset.preview.still_recording.open")}
        </a>
      </p>
    {/if}
  </div>
  {#snippet footer()}
    <Button
      label={t("toolset.preview.cancel")}
      disabled={applying}
      onclick={cancel}
    />
    <Button
      variant="primary"
      label={t("toolset.preview.apply")}
      disabled={stale || !ready}
      busy={applying}
      onclick={onapply}
    />
  {/snippet}
</Dialog>

<style>
  .content {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
  }

  .content:focus {
    outline: none;
  }

  p {
    margin: 0;
  }

  .crumb {
    color: var(--color-text-muted);
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
    overflow-wrap: anywhere;
  }

  .stale {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-2) var(--space-3);
    padding: var(--space-2) var(--space-3);
    border: var(--border-width) solid var(--color-warm);
    border-radius: var(--radius-control);
  }

  .stale span {
    flex: 1 1 calc(var(--space-8) * 3);
  }

  dl {
    margin: 0;
  }

  dl div {
    display: flex;
    gap: var(--space-3);
    padding-block: var(--space-2);
    border-block-end: var(--border-width) solid var(--color-line);
  }

  dl div:last-child {
    border-block-end: 0;
  }

  /* A22 `.pk`: nhãn 52 px. */
  dt {
    flex: none;
    inline-size: calc(var(--space-7) + var(--space-1));
    font-weight: var(--font-weight-strong);
  }

  .on {
    color: var(--color-accent);
  }

  .off {
    color: var(--color-error);
  }

  .change {
    color: var(--color-warm);
  }

  .keep {
    color: var(--color-text-muted);
  }

  dd {
    flex: 1;
    min-inline-size: 0;
    margin: 0;
    overflow-wrap: anywhere;
  }
</style>
