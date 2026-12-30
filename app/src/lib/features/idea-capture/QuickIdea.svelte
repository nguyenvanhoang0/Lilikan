<!--
  Ô ghi ý một dòng (phiếu P-B69; A26 `.qpop2`), dùng ở con trỏ vùng viết và ở đầu bảng Ý tưởng. Enter lưu, Esc bỏ;
  phím đang thuộc bộ gõ thì để bộ gõ xử lý. Kho bận thì ô giữ nguyên chữ.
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
    // Đang ghi: giữ focus và chữ, chưa nhận phím.
    readonly?: boolean;
    // Esc đóng ô, kể cả khi ô trống.
    cancelable?: boolean;
  }

  let {
    value = $bindable(),
    disabled = false,
    busy,
    onsave,
    oncancel,
    readonly = false,
    cancelable = oncancel !== undefined,
  }: Props = $props();

  const id = $props.id();
  let field: HTMLInputElement;
  let blank = $state(false);
  let refused = $state(false);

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

  function onkeydown(event: KeyboardEvent): void {
    if (isComposing(event)) return;
    if (readonly) {
      // Phím tắt khác của app vẫn chạy; Esc không được đóng nơi chứa ô khi ý còn đang ghi.
      if (event.key === "Escape") event.stopPropagation();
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
  <input
    type="text"
    autocomplete="off"
    aria-label={t("idea_capture.quick.title")}
    aria-describedby={`${id}-hint`}
    aria-invalid={error !== undefined}
    placeholder={t("idea_capture.quick.placeholder")}
    {disabled}
    {readonly}
    bind:this={field}
    bind:value
    oninput={() => (blank = false)}
    {onkeydown}
  />
  <small id={`${id}-hint`}>
    <span class="error" role="alert">{error ?? ""}</span>
    {t("idea_capture.quick.hint")}
  </small>
</div>

<style>
  .quick {
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
    font-family: var(--font-ui);
  }

  input {
    box-sizing: border-box;
    inline-size: 100%;
    min-block-size: var(--control-height);
    padding: 0 var(--space-3);
    border: var(--border-width) solid var(--color-accent);
    border-radius: var(--radius-control);
    background: var(--color-paper);
    color: var(--color-text);
    font: inherit;
    font-size: var(--font-size-body);
  }

  input::placeholder {
    color: var(--color-text-muted);
  }

  input[aria-invalid="true"] {
    border-color: var(--color-error);
  }

  input:focus-visible {
    outline: var(--focus-ring-width) solid var(--color-focus);
    outline-offset: 0;
  }

  input:disabled {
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
