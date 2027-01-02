<!-- Ô ghi chú của một phiên (phiếu P-F49, ca 8): chỉ đóng khi ghi xong, lỗi báo ngay dưới ô. -->
<script lang="ts">
  import { onMount, tick, untrack } from "svelte";
  import { t } from "../../i18n/translate";
  import Button from "../../ui/basic/Button.svelte";
  import TextField from "../../ui/basic/TextField.svelte";
  import { isComposing } from "../../ui/overlay/keyboard";
  import { askAboutForm, retyped } from "../../workspace/pending-form.svelte";
  import type { WriteProblem } from "./write-problem";

  interface Props {
    initial?: string;
    locked: boolean;
    onsave: (body: string) => Promise<WriteProblem | null>;
    // `unsure`: bỏ khi chưa biết lượt vừa gửi đã ghi hay chưa.
    onclose: (unsure: boolean) => void;
  }

  let { initial = "", locked, onsave, onclose }: Props = $props();

  let root: HTMLDivElement;
  let body = $state(untrack(() => initial));
  let busy = $state(false);
  let blank = $state(false);
  let problem = $state.raw<WriteProblem | null>(null);
  const unsure = $derived(problem?.pending === true);

  const close = () => onclose(unsure);

  askAboutForm({
    open: () => !locked,
    dirty: () => retyped(body, initial),
    sending: () => busy,
    discard: close,
  });

  onMount(() => root.querySelector("input")?.focus());

  async function save(): Promise<void> {
    if (busy || locked) return;
    const text = body.trim();
    if (!text) {
      blank = true;
      return;
    }
    if (text === initial) return close();
    busy = true;
    const found = await onsave(text);
    busy = false;
    problem = found;
    if (found === null) return onclose(false);
    await tick();
    // Ô đang gõ vừa bị khóa, chờ thử lại hoặc bỏ. Trình duyệt chưa kịp bỏ tiêu điểm khỏi ô khóa nên phải hỏi cả nó.
    const active = root?.ownerDocument.activeElement;
    if (active?.matches("body, input:disabled"))
      root.querySelector<HTMLElement>("[data-save] button")?.focus();
  }

  function onkeydown(event: KeyboardEvent): void {
    if (isComposing(event)) return;
    if (event.key === "Escape") {
      event.preventDefault();
      event.stopPropagation();
      close();
    } else if (
      event.key === "Enter" &&
      event.target instanceof HTMLInputElement
    ) {
      event.preventDefault();
      void save();
    }
  }
</script>

<!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
<div
  class="form"
  role="group"
  aria-label={t("journey.notes.label")}
  bind:this={root}
  {onkeydown}
>
  <TextField
    label={t("journey.notes.label")}
    bind:value={body}
    disabled={unsure}
    error={blank ? t("journey.notes.blank") : undefined}
    oninput={() => {
      blank = false;
      problem = null;
    }}
  />
  {#if problem}<p role="alert">{problem.message}</p>{/if}
  <div class="actions">
    <Button
      label={t(unsure ? "journey.drop" : "journey.cancel")}
      onclick={close}
    />
    <span data-save>
      <Button
        variant="primary"
        label={t(unsure ? "journey.retry" : "journey.notes.save")}
        {busy}
        disabled={locked}
        onclick={() => void save()}
      />
    </span>
  </div>
</div>

<style>
  .form {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
    inline-size: 100%;
    max-inline-size: calc(var(--space-8) * 6);
    padding-block: var(--space-2);
  }

  .actions {
    display: flex;
    justify-content: flex-end;
    gap: var(--space-2);
  }

  p {
    margin: 0;
    color: var(--color-error);
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
  }
</style>
