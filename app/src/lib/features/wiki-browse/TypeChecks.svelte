<!-- Nhóm ô chọn nhãn, dùng ở hộp «Nhãn» và trang tạo hồ sơ (phiếu P-E05). -->
<script lang="ts">
  import Checkbox from "../../ui/basic/Checkbox.svelte";
  import type { WikiTypeEntry } from "../../types/gen/WikiTypeEntry";

  interface Props {
    // Đã qua t().
    legend: string;
    types: readonly WikiTypeEntry[];
    // Theo thứ tự gắn: nhãn đầu là nhãn chính (A15 §3).
    chosen: readonly string[];
    disabled?: boolean;
    onchange: (chosen: string[]) => void;
  }

  let { legend, types, chosen, disabled = false, onchange }: Props = $props();
</script>

<fieldset>
  <legend>{legend}</legend>
  {#each types as { code, name } (code)}
    <Checkbox
      label={name}
      checked={chosen.includes(code)}
      {disabled}
      onchange={(on: boolean) => {
        const others = chosen.filter((other) => other !== code);
        onchange(on ? [...others, code] : others);
      }}
    />
  {/each}
</fieldset>

<style>
  fieldset {
    display: grid;
    grid-template-columns: repeat(
      auto-fill,
      minmax(calc(var(--space-8) * 3), 1fr)
    );
    gap: 0 var(--space-4);
    min-inline-size: 0;
    margin: 0;
    padding: 0;
    border: 0;
  }

  legend {
    padding: 0;
    color: var(--color-text-muted);
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
  }
</style>
