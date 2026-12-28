<!-- Hộp hai bước của mọi lần đổi cấu trúc (phiếu P-B79; A21 `.dlg2.wide`): bước 1 chọn nơi đến, bước 2 xem số đổi;
     chỉ bước 2 ghi. Không có `first` thì hộp mở thẳng ở bước xem trước (Thứ tự kể). Nơi dùng gắn hộp khi mở và gỡ
     ở `onclosed`. -->
<script lang="ts">
  import { onMount, tick, type Snippet } from "svelte";
  import { t } from "../../i18n/translate";
  import Button from "../../ui/basic/Button.svelte";
  import ErrorState from "../../ui/basic/ErrorState.svelte";
  import Dialog from "../../ui/overlay/Dialog.svelte";
  import { showToast } from "../../shell/toast";
  import type { MoveDone, MoveFailed, MoveOutcome } from "./structure";

  interface Props {
    // Chữ dưới đây đều đã qua t().
    title: string;
    crumb: string;
    firstStep?: string;
    primary: string;
    // Lựa chọn ở bước 1 đủ để ghi.
    ready: boolean;
    // Vị trí kể đã đổi sau bản đang xem.
    stale: boolean;
    onrefresh: () => void;
    onsubmit: () => Promise<MoveOutcome>;
    // Hộp đã đóng hẳn và focus đã về nơi mở.
    onclosed: () => void;
    // Chạy đúng một lần cho lượt đã ghi, kể cả khi màn bị gỡ trước lúc hộp đóng xong.
    ondone: (outcome: MoveDone) => void;
    first?: Snippet;
    preview: Snippet;
  }

  let {
    title,
    crumb,
    firstStep,
    primary,
    ready,
    stale,
    onrefresh,
    onsubmit,
    onclosed,
    ondone,
    first,
    preview,
  }: Props = $props();

  let open = $state(true);
  let previewing = $state(false);
  let pending = $state(false);
  let root: HTMLDivElement;
  let previewBox = $state<HTMLDivElement>();
  let removed = false;
  let outcome = $state.raw<MoveDone>();
  let reported = false;
  let failure = $state.raw<MoveFailed | null>(null);

  const second = $derived(previewing || first === undefined);

  // Bước 1 bắt đầu ở ô Quyển. Bước 2 đặt focus vào vùng xem trước, không vào nút ghi: giữ Enter ở «Tiếp» không
  // được ghi luôn.
  async function focusStep(): Promise<void> {
    await tick();
    if (second) previewBox?.focus();
    else root.querySelector<HTMLElement>("[role=combobox]")?.focus();
  }

  function show(step: "first" | "preview"): void {
    previewing = step === "preview";
    void focusStep();
  }

  function refresh(): void {
    failure = null;
    onrefresh();
    void focusStep();
  }

  async function submit(): Promise<void> {
    if (!ready || stale || pending) return;
    pending = true;
    failure = null;
    let result: MoveOutcome;
    try {
      result = await onsubmit();
    } finally {
      pending = false;
    }
    if (result.kind === "done") {
      outcome = result;
      if (removed) report();
      else open = false;
    } else if (removed) {
      showToast({ message: t("structure.toast.unsaved") });
    } else if (result.kind === "failed") {
      failure = result;
    } else {
      void focusStep();
    }
  }

  function report(): void {
    if (!outcome || reported) return;
    reported = true;
    ondone(outcome);
  }

  onMount(() => {
    void focusStep();
    // `Dialog` trả focus về nơi mở trong lượt xử lý `close`. Chờ hết lượt đó rồi mới báo và gỡ hộp, để thông báo
    // và chỗ focus kế tiếp không bị ghi đè.
    const onClose = () => {
      globalThis.setTimeout(() => {
        report();
        onclosed();
      });
    };
    root.addEventListener("close", onClose, true);
    const box = root;
    return () => {
      box.removeEventListener("close", onClose, true);
      removed = true;
      report();
    };
  });
</script>

<div bind:this={root}>
  <Dialog bind:open {title} size="preview" busy={pending}>
    <div class="content">
      {#if first}
        <ol class="steps" aria-label={t("structure.dialog.steps")}>
          <li aria-current={second ? undefined : "step"}>{firstStep}</li>
          <li aria-current={second ? "step" : undefined}>
            {t("structure.dialog.step_preview")}
          </li>
        </ol>
      {/if}
      <p class="crumb">{crumb}</p>
      {#if first && !second}
        {@render first()}
      {:else}
        {#if stale && !outcome}
          <div class="band" role="alert">
            <svg viewBox="0 0 24 24" aria-hidden="true">
              <path d="M12 4 2.5 20h19L12 4ZM12 10v4M12 17h.01" />
            </svg>
            <span>{t("structure.dialog.stale")}</span>
            <Button
              label={t("structure.dialog.review_again")}
              onclick={refresh}
            />
          </div>
        {/if}
        <div
          class="preview"
          role="group"
          aria-label={t("structure.dialog.preview")}
          tabindex="-1"
          bind:this={previewBox}
        >
          {@render preview()}
        </div>
        {#if failure}
          <ErrorState error={failure.error} />
          {#if failure.volume_left}
            <p class="note">{t("structure.dialog.volume_left")}</p>
          {/if}
        {/if}
      {/if}
    </div>
    {#snippet footer()}
      {#if first && second}
        <span class="back">
          <Button
            label={t("structure.dialog.back")}
            disabled={pending}
            onclick={() => show("first")}
          />
        </span>
      {/if}
      <Button
        label={t("structure.dialog.cancel")}
        disabled={pending}
        onclick={() => (open = false)}
      />
      {#if second}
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
          label={t("structure.dialog.next")}
          variant="primary"
          disabled={!ready}
          onclick={() => show("preview")}
        />
      {/if}
    {/snippet}
  </Dialog>
</div>

<style>
  .content {
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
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
  }

  .content :global(.lead) {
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

  .preview {
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
    outline: none;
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
