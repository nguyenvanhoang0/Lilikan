<!-- Bốn mẫu lịch của lõi (A16 mục 2, `.lh-tpl2`): bấm một thẻ là chọn ngay, nên thẻ là nút chứ không phải ô chọn. -->
<script lang="ts">
  import { t } from "../../i18n/translate";
  import type { CursorPoint, Position, TemplateCode } from "./calendar";
  import { readingText, TEMPLATE_CODES, templateName } from "./labels";
  import { TEMPLATES } from "./templates";

  interface Props {
    label: string;
    // Thời điểm dùng làm ví dụ cách ghi.
    point: CursorPoint;
    example: (code: TemplateCode, point: CursorPoint) => Position | null;
    disabled: boolean;
    onpick: (code: TemplateCode) => void;
  }

  let { label, point, example, disabled, onpick }: Props = $props();
</script>

<div class="cards" role="group" aria-label={label}>
  {#each TEMPLATE_CODES as code (code)}
    {@const position = example(code, point)}
    <button type="button" {disabled} onclick={() => onpick(code)}>
      <b>{templateName(code)}</b>
      <small>{t(`calendar.template.${code}.text`)}</small>
      {#if position}
        <small>
          {t("calendar.template.example", {
            text: readingText({ levels: TEMPLATES[code] }, position),
          })}
        </small>
      {/if}
    </button>
  {/each}
</div>

<style>
  .cards {
    display: grid;
    grid-template-columns: repeat(
      auto-fit,
      minmax(calc(var(--space-6) * 5), 1fr)
    );
    gap: var(--space-2);
    inline-size: 100%;
  }

  button {
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
    padding: var(--space-3);
    border: var(--border-width) solid var(--color-line);
    border-radius: var(--radius-control);
    background: var(--color-paper);
    color: var(--color-text);
    font: inherit;
    text-align: start;
    cursor: pointer;
  }

  button:hover:not(:disabled) {
    background: var(--color-selected);
  }

  button:disabled {
    color: var(--color-text-muted);
    cursor: default;
    opacity: 0.55;
  }

  button:focus-visible {
    outline: var(--focus-ring-width) solid var(--color-focus);
    outline-offset: var(--focus-ring-width);
  }

  small {
    color: var(--color-text-muted);
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
  }
</style>
