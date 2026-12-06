<!-- Trạng thái lỗi (phiếu P-B06): nhận một AppError, hiện theo `hien` của mã trong loi.toml.
     Giá trị ngoài danh mục coi là `internal.bug` (MHT-03), xác thực bằng bộ kiểm sinh sẵn ở bridge.
     `dialog` thuộc lớp phủ (P-B07): thành phần hiện tạm như `banner` để lỗi luôn thấy được; ráp với
     hộp thoại ở nơi dùng (P-B03, P-B05; quyết định Q2 06/12). -->
<script lang="ts">
  import { isAppError } from "../../bridge/gen/commands";
  import { t } from "../../i18n/translate";
  import type { AppError } from "../../types/gen/AppError";
  import { ERROR_CODE, ERROR_RETRY } from "../../types/gen/codes";
  import { ERROR_CATALOG } from "../../types/gen/error-catalog";
  import Button from "./Button.svelte";

  interface Props {
    // Giá trị lỗi nhận từ bridge; kiểm lại ở đây vì thành phần không tin nơi gọi.
    error: unknown;
    // Câu báo theo ngữ cảnh, đã dịch (ví dụ "Chưa lưu được."); bỏ trống dùng câu theo mã `loi.<code>`.
    message?: string;
    // Có `retry` của mã và nơi gọi cho phép thì hiện "Thử lại".
    onretry?: () => void;
    // Mở chi tiết chẩn đoán; `detail` không hiện nguyên cho tác giả.
    ondetails?: () => void;
  }

  let { error, message, onretry, ondetails }: Props = $props();

  const INTERNAL_BUG: AppError = {
    code: ERROR_CODE["internal.bug"],
    retry: ERROR_RETRY["internal.bug"],
    detail: null,
    fields: null,
  };

  const shown = $derived(isAppError(error) ? error : INTERNAL_BUG);
  const presentation = $derived(
    ERROR_CATALOG[shown.code as keyof typeof ERROR_CATALOG].presentation,
  );
  // Câu mặc định theo khóa `loi.<code>` (Hợp đồng giao tiếp §4, quyết định Q2 06/12); mã chưa có câu
  // thì dùng câu chung thay vì hiện khóa thô cho tác giả.
  const defaultText = $derived.by(() => {
    const key = `loi.${shown.code}`;
    const text = t(key);
    return text === key ? t("ui.basic.error_state.message") : text;
  });
  const text = $derived(message ?? defaultText);
  const canRetry = $derived(shown.retry && onretry !== undefined);
</script>

{#snippet warning()}
  <svg class="glyph" viewBox="0 0 24 24" aria-hidden="true">
    <path
      d="M12 4 2.8 19.5h18.4ZM12 10v4.5M12 17.2h.01"
      fill="none"
      stroke="currentColor"
      stroke-width="1.8"
      stroke-linecap="round"
      stroke-linejoin="round"
    />
  </svg>
{/snippet}

{#snippet actions()}
  {#if canRetry || ondetails}
    <span class="actions">
      {#if canRetry}
        <Button
          variant="primary"
          label={t("ui.basic.error_state.retry")}
          onclick={() => onretry?.()}
        />
      {/if}
      {#if ondetails}
        <Button
          label={t("ui.basic.error_state.details")}
          onclick={() => ondetails?.()}
        />
      {/if}
    </span>
  {/if}
{/snippet}

{#if presentation === "inline"}
  <p class="inline" role="alert" data-presentation={presentation}>
    {@render warning()}<span>{text}</span>
  </p>
{:else if presentation === "toast"}
  <div class="toast" role="status" data-presentation={presentation}>
    <span class="message">{@render warning()}<span>{text}</span></span>
    {@render actions()}
  </div>
{:else}
  <div class="banner" role="alert" data-presentation={presentation}>
    <span class="message">{@render warning()}<strong>{text}</strong></span>
    {@render actions()}
  </div>
{/if}

<style>
  .inline,
  .toast,
  .banner {
    font-family: var(--font-ui);
    color: var(--color-text);
  }

  .inline {
    display: flex;
    align-items: center;
    gap: var(--space-1);
    margin: 0;
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
    color: var(--color-error);
  }

  .toast,
  .banner {
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
    padding: var(--space-3) var(--space-4);
    font-size: var(--font-size-body);
    line-height: var(--line-height-body);
  }

  .banner {
    border: var(--border-width) solid var(--color-error);
    border-radius: var(--radius-control);
    background: var(--color-error-bg);
  }

  .toast {
    max-inline-size: calc(var(--space-8) * 5);
    border: var(--border-width) solid var(--color-line);
    border-radius: var(--radius-panel);
    background: var(--color-paper);
    box-shadow: var(--shadow-overlay);
  }

  .message {
    display: flex;
    align-items: flex-start;
    gap: var(--space-2);
  }

  .message .glyph {
    color: var(--color-error);
    margin-block-start: calc((var(--line-height-body) - 1em) / 2);
  }

  .glyph {
    flex: none;
    inline-size: 1em;
    block-size: 1em;
  }

  .actions {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-2);
  }
</style>
