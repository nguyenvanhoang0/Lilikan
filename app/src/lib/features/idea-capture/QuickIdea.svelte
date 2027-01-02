<!--
  Ô ghi ý (phiếu P-B69; A26 `.qpop2`), dùng ở con trỏ vùng viết và ở đầu bảng Ý tưởng: cao một dòng, dài ra theo chữ.
  Enter lưu, Shift+Enter xuống dòng, Esc bỏ; phím đang thuộc bộ gõ thì để bộ gõ xử lý. Kho bận thì ô giữ nguyên chữ.
-->
<script lang="ts">
  import { t } from "../../i18n/translate";
  import { isComposing } from "../../ui/overlay/keyboard";
  import { ideaText } from "../../workspace/idea-text";
  import type { SaveOutcome } from "./ideas";

  interface Props {
    value: string;
    disabled?: boolean;
    // Kho đang bận: câu báo hết khi kho hết bận.
    busy: boolean;
    onsave: (text: string) => SaveOutcome;
    // Esc. Thiếu thì Esc chỉ xóa chữ đang gõ.
    oncancel?: () => void;
    // Đang ghi: vẫn gõ thêm được, chưa nhận Enter và Esc.
    sending?: boolean;
    // Bộ gõ bắt đầu hay vừa chốt một từ.
    oncomposing?: (active: boolean) => void;
    // Chữ sắp gõ hay sắp xóa thay toàn bộ chữ trong ô.
    onreplacing?: () => void;
    // Esc đóng ô, kể cả khi ô trống.
    cancelable?: boolean;
  }

  let {
    value = $bindable(),
    disabled = false,
    busy,
    onsave,
    oncancel,
    sending = false,
    oncomposing,
    onreplacing,
    cancelable = oncancel !== undefined,
  }: Props = $props();

  const id = $props.id();
  // Ghi quá nửa giây mới báo, để lượt ghi thường không nhấp nháy (phiếu P-F45, hàng 21).
  const SLOW_MS = 500;
  let field: HTMLTextAreaElement;
  let blank = $state(false);
  let refused = $state(false);
  let slow = $state(false);
  $effect(() => {
    if (!sending) return;
    const timer = globalThis.setTimeout(() => (slow = true), SLOW_MS);
    return () => {
      globalThis.clearTimeout(timer);
      slow = false;
    };
  });

  const error = $derived(
    blank
      ? t("idea_capture.quick.blank")
      : refused && busy
        ? t("loi.db.busy")
        : undefined,
  );

  export function focus(): void {
    field.focus();
    field.select();
  }

  function onbeforeinput({ inputType }: InputEvent): void {
    const whole =
      value !== "" &&
      field.selectionStart === 0 &&
      field.selectionEnd === field.value.length;
    // Hoàn tác không phải là thay chữ.
    if (whole && !inputType.startsWith("history")) onreplacing?.();
  }

  function onkeydown(event: KeyboardEvent): void {
    if (isComposing(event)) return;
    // Shift+Enter xuống dòng, như ô chữ nhiều dòng.
    if (event.key === "Enter" && event.shiftKey) return;
    if (sending) {
      // Phím tắt khác của app vẫn chạy; Esc không được đóng nơi chứa ô khi ý còn đang ghi.
      if (event.key === "Escape") event.stopPropagation();
      if (event.key === "Enter") event.preventDefault();
      return;
    }
    if (event.key === "Enter") {
      event.preventDefault();
      if (event.repeat) return;
      const text = ideaText(value);
      blank = text === undefined;
      if (text === undefined) return;
      const outcome = onsave(text);
      refused = outcome === "busy";
      if (outcome === "saved") value = "";
    } else if (event.key === "Escape") {
      // Ô trống ở bảng thì để Esc đi tiếp, ví dụ để đóng cửa sổ lớn.
      if (!cancelable && value === "" && !blank) return;
      event.preventDefault();
      event.stopPropagation();
      value = "";
      blank = false;
      refused = false;
      oncancel?.();
    }
  }
</script>

<div class="quick">
  <textarea
    rows="1"
    autocomplete="off"
    aria-label={t("idea_capture.quick.title")}
    aria-describedby={`${id}-hint`}
    aria-invalid={error !== undefined}
    aria-busy={slow || undefined}
    placeholder={t("idea_capture.quick.placeholder")}
    {disabled}
    bind:this={field}
    bind:value
    {onbeforeinput}
    oninput={() => (blank = false)}
    oncompositionstart={() => oncomposing?.(true)}
    oncompositionend={() => oncomposing?.(false)}
    {onkeydown}></textarea>
  <small id={`${id}-hint`}>
    <span class="error" role="alert">{error ?? ""}</span>
    {#if slow}
      <span role="status">{t("idea_capture.quick.saving")}</span>
    {:else}{t("idea_capture.quick.hint")}{/if}
  </small>
</div>

<style>
  .quick {
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
    font-family: var(--font-ui);
  }

  textarea {
    display: block;
    /* Dài ra theo chữ, tới sáu dòng thì cuộn. */
    field-sizing: content;
    max-block-size: calc(6lh + var(--space-2));
    resize: none;
    box-sizing: border-box;
    inline-size: 100%;
    min-block-size: var(--control-height);
    padding: var(--space-1) var(--space-3);
    border: var(--border-width) solid var(--color-accent);
    border-radius: var(--radius-control);
    background: var(--color-paper);
    color: var(--color-text);
    font: inherit;
    font-size: var(--font-size-body);
    line-height: var(--line-height-body);
    overflow-wrap: anywhere;
  }

  textarea::placeholder {
    color: var(--color-text-muted);
  }

  textarea[aria-invalid="true"] {
    border-color: var(--color-error);
  }

  textarea:focus-visible {
    outline: var(--focus-ring-width) solid var(--color-focus);
    outline-offset: 0;
  }

  textarea:disabled {
    border-color: var(--color-line);
    background: var(--color-bg);
    color: var(--color-text-muted);
  }

  small {
    color: var(--color-text-muted);
    font-size: var(--font-size-label);
    line-height: var(--line-height-label);
  }

  .error {
    color: var(--color-error);
  }
</style>
