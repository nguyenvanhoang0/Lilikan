<!-- Khối chung khi một công cụ đang tắt (phiếu P-F62): câu nêu công cụ và nơi nó tắt, lối bật đúng dòng, và một dòng
     cho biết dữ liệu cũ còn không. Lối bật là liên kết nên quay lại thì về đúng chỗ này. -->
<script lang="ts">
  import { t } from "../i18n/translate";
  import { toolOffHref, toolOffText, type ToolOff } from "./tool-off";

  interface Props {
    off: ToolOff;
    // Chữ đã qua t().
    note?: string;
  }

  let { off, note }: Props = $props();
</script>

<div class="tool-off" role="status" data-tool-off={off.module}>
  <p>
    {toolOffText(off)}
    {#if note}<span>{note}</span>{/if}
  </p>
  <a href={toolOffHref(off)}>
    {t("shell.tool_off.open", { name: t(`toolset.module.${off.module}`) })}
  </a>
</div>

<style>
  .tool-off {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-2) var(--space-3);
    box-sizing: border-box;
    padding: var(--space-2) var(--space-3);
    border: var(--border-width) solid
      color-mix(in srgb, var(--color-warm) 28%, transparent);
    border-radius: var(--radius-control);
    background: color-mix(in srgb, var(--color-warm) 10%, var(--color-paper));
    color: var(--color-text);
    font-family: var(--font-ui);
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
  }

  p {
    flex: 1 1 calc(var(--space-8) * 2);
    min-inline-size: 0;
    margin: 0;
    overflow-wrap: anywhere;
  }

  span {
    color: var(--color-text-muted);
  }

  /* Cùng dáng với nút thường của bộ thành phần. */
  a {
    display: inline-flex;
    align-items: center;
    box-sizing: border-box;
    min-block-size: var(--control-height);
    padding-inline: var(--space-3);
    border: var(--border-width) solid var(--color-control-line);
    border-radius: var(--radius-control);
    background: var(--color-paper);
    color: var(--color-text);
    font-size: var(--font-size-body);
    text-decoration: none;
  }

  a:hover {
    background: var(--color-selected);
  }

  a:focus-visible {
    outline: var(--focus-ring-width) solid var(--color-focus);
    outline-offset: var(--focus-ring-width);
  }
</style>
