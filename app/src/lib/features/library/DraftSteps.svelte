<!-- Khung hai bước của hộp «Đưa vào Truyện» và «Tạo Chương từ bản thảo» (phiếu P-B60; A21 `.dlg2.wide`): bước 1 chọn
     nơi nhận, bước 2 xem trước; chỉ bước 2 ghi. Cùng cấu trúc với `structure/MoveSteps.svelte` (P-B79), chép lại vì
     hai thư mục không import chéo; thêm chỗ hiện lỗi đọc và lỗi ghi. Nơi dùng gắn hộp khi mở và gỡ ở `onclosed`. -->
<script lang="ts">
  import { onMount, tick, untrack, type Snippet } from "svelte";
  import { t } from "../../i18n/translate";
  import Button from "../../ui/basic/Button.svelte";
  import ErrorState from "../../ui/basic/ErrorState.svelte";
  import LoadingState from "../../ui/basic/LoadingState.svelte";
  import Dialog from "../../ui/overlay/Dialog.svelte";
  import { writeErrorText, type WriteOutcome } from "./draft-moves";

  interface Props {
    // Chữ dưới đây đều đã qua t().
    title: string;
    crumb: string;
    firstStep: string;
    primary: string;
    // Đang đọc dữ liệu cho bước 1.
    loading: boolean;
    loadError: unknown;
    onreload: () => void;
    // Lựa chọn ở bước 1 đủ để ghi.
    ready: boolean;
    // Lựa chọn hiện tại; đổi thì lỗi của lượt ghi trước không còn đúng.
    choice: string;
    onrefresh: () => void;
    // Ném lỗi khi lệnh lỗi; hộp giữ mở để thử lại.
    onsubmit: () => Promise<WriteOutcome>;
    // Hộp đã đóng hẳn và focus đã về nơi mở.
    onclosed: () => void;
    first: Snippet;
    preview: Snippet;
  }

  let {
    title,
    crumb,
    firstStep,
    primary,
    loading,
    loadError,
    onreload,
    ready,
    choice,
    onrefresh,
    onsubmit,
    onclosed,
    first,
    preview,
  }: Props = $props();

  let open = $state(true);
  let previewing = $state(false);
  let pending = $state(false);
  let stale = $state(false);
  let unsaved = $state(false);
  let error = $state.raw<unknown>(null);
  let root: HTMLDivElement;
  let previewBox = $state<HTMLDivElement>();

  // Bước 1 bắt đầu ở ô chọn đầu tiên. Bước 2 đặt focus vào vùng xem trước, không vào nút ghi: giữ Enter ở «Tiếp»
  // không được ghi luôn.
  async function focusStep(): Promise<void> {
    await tick();
    if (previewing) previewBox?.focus();
    else
      root
        .querySelector<HTMLElement>(
          ".first :is([role=combobox], [aria-haspopup], button)",
        )
        ?.focus();
  }

  $effect(() => {
    if (!loading) void untrack(focusStep);
  });

  $effect(() => {
    void choice;
    error = null;
    unsaved = false;
  });

  function show(step: "first" | "preview"): void {
    previewing = step === "preview";
    void focusStep();
  }

  function refresh(): void {
    stale = false;
    onrefresh();
    void focusStep();
  }

  async function submit(): Promise<void> {
    if (!ready || stale || pending) return;
    pending = true;
    error = null;
    unsaved = false;
    try {
      const outcome = await onsubmit();
      stale = outcome === "stale";
      unsaved = outcome === "unsaved";
      if (outcome === "done") open = false;
      else void focusStep();
    } catch (received) {
      error = received;
    } finally {
      pending = false;
    }
  }

  onMount(() => {
    // `Dialog` trả focus về nơi mở trong lượt xử lý `close`. Chờ hết lượt đó rồi mới báo, để chỗ focus kế tiếp
    // không bị ghi đè.
    let timer: ReturnType<typeof globalThis.setTimeout> | undefined;
    const onClose = () => {
      timer = globalThis.setTimeout(onclosed);
    };
    root.addEventListener("close", onClose, true);
    return () => {
      globalThis.clearTimeout(timer);
      root.removeEventListener("close", onClose, true);
    };
  });
</script>

<div bind:this={root}>
  <!-- Đang ghi thì chưa đóng được: đóng lúc này sẽ giấu mất lỗi. -->
  <Dialog
    bind:open
    {title}
    size="preview"
    oncancel={() => {
      if (pending) open = true;
    }}
  >
    <div class="content">
      <ol class="steps" aria-label={t("library.move.steps")}>
        <li aria-current={previewing ? undefined : "step"}>{firstStep}</li>
        <li aria-current={previewing ? "step" : undefined}>
          {t("library.move.step_preview")}
        </li>
      </ol>
      <p class="crumb">{crumb}</p>
      {#if loadError !== null}
        <ErrorState error={loadError} onretry={onreload} />
      {/if}
      {#if loading}
        <LoadingState />
      {:else if !previewing}
        <div class="first">{@render first()}</div>
      {:else}
        {#if stale}
          <div class="band" role="alert">
            <svg viewBox="0 0 24 24" aria-hidden="true">
              <path d="M12 4 2.5 20h19L12 4ZM12 10v4M12 17h.01" />
            </svg>
            <span>{t("library.move.stale")}</span>
            <Button label={t("library.move.review_again")} onclick={refresh} />
          </div>
        {/if}
        <div
          class="preview"
          role="group"
          aria-label={t("library.move.preview")}
          tabindex="-1"
          bind:this={previewBox}
        >
          {@render preview()}
        </div>
        {#if unsaved}
          <p class="unsaved" role="alert">{t("library.move.unsaved")}</p>
        {/if}
        {#if error !== null}
          <ErrorState
            {error}
            message={writeErrorText(error)}
            onretry={() => void submit()}
          />
        {/if}
      {/if}
    </div>
    {#snippet footer()}
      {#if previewing}
        <span class="back">
          <Button
            label={t("library.move.back")}
            disabled={pending}
            onclick={() => show("first")}
          />
        </span>
      {/if}
      <Button
        label={t("library.move.cancel")}
        disabled={pending}
        onclick={() => (open = false)}
      />
      {#if previewing}
        <Button
          label={primary}
          variant="primary"
          disabled={!ready || stale}
          busy={pending}
          onclick={(event: MouseEvent) => {
            // Lần bấm thứ hai của cú bấm đúp ở «Tiếp» rơi đúng vào nút này.
            if (event.detail <= 1) void submit();
          }}
        />
      {:else}
        <Button
          label={t("library.move.next")}
          variant="primary"
          disabled={!ready || loading}
          onclick={() => show("preview")}
        />
      {/if}
    {/snippet}
  </Dialog>
</div>

<style>
  .content,
  .first,
  .preview {
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
  }

  .preview {
    outline: none;
  }

  .steps {
    display: flex;
    gap: var(--space-2);
    margin: 0;
    padding: 0;
    color: var(--color-text-muted);
    font-size: var(--font-size-label);
    line-height: var(--line-height-label);
    list-style: none;
  }

  .steps li + li::before {
    content: "›";
    margin-inline-end: var(--space-2);
    font-weight: var(--font-weight-regular);
  }

  .steps [aria-current] {
    color: var(--color-text);
    font-weight: var(--font-weight-strong);
  }

  .crumb {
    margin: 0;
    color: var(--color-text-muted);
    font-size: var(--font-size-label);
    line-height: var(--line-height-label);
    overflow-wrap: anywhere;
  }

  .content :global(.lead),
  .unsaved {
    margin: 0;
  }

  .content :global(.note) {
    margin: 0;
    color: var(--color-text-muted);
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
  }

  /* Hàng «nhãn | ô chọn» của A21 `.frow`. */
  .content :global(.field) {
    display: grid;
    grid-template-columns: var(--space-8) minmax(0, 1fr);
    align-items: center;
    gap: var(--space-3);
  }

  .content :global(.field > span:first-child) {
    color: var(--color-text-muted);
    font-size: var(--font-size-secondary);
  }

  /* Hai ô chọn của A21 cùng bề rộng; `Picker` tự giới hạn bề rộng nút của nó. */
  .content :global(.field .picker) {
    --picker-trigger-max-width: 100%;
    display: flex;
  }

  .content :global(.field .trigger) {
    flex: 1;
  }

  .content :global(.field .trigger .value) {
    flex: 1;
    text-align: start;
  }

  /* Khối «trước → sau» của A21 `.diff`. */
  .content :global(.diff) {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
    padding: var(--space-3);
    border-radius: var(--radius-control);
    background: var(--color-bg);
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
  }

  .content :global(.diff p) {
    margin: 0;
    overflow-wrap: anywhere;
  }

  .content :global(.diff b) {
    font-weight: var(--font-weight-strong);
  }

  .band {
    display: flex;
    align-items: center;
    gap: var(--space-3);
    padding: var(--space-2) var(--space-3);
    border: var(--border-width) solid
      color-mix(in srgb, var(--color-warm) 30%, transparent);
    border-radius: var(--radius-control);
    background: color-mix(in srgb, var(--color-warm) 10%, var(--color-paper));
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
  }

  .band span {
    flex: 1;
    min-inline-size: 0;
  }

  .band svg {
    flex: none;
    inline-size: var(--space-4);
    block-size: var(--space-4);
    fill: none;
    stroke: var(--color-warm);
    stroke-width: 1.8;
    stroke-linecap: round;
    stroke-linejoin: round;
  }

  .back {
    margin-inline-end: auto;
  }
</style>
