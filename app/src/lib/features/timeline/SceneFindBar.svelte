<!-- Thanh trên danh sách của tab Timeline (phiếu P-F82): ô «Tìm cảnh», «Loại cảnh» và số cảnh khớp. Dính ở đầu vùng
     cuộn để gõ tiếp được khi danh sách đã cuộn tới cảnh khớp. -->
<script lang="ts">
  import { t } from "../../i18n/translate";
  import type { TlSceneType } from "../../types/gen/TlSceneType";
  import Button from "../../ui/basic/Button.svelte";
  import Dropdown from "../../ui/overlay/Dropdown.svelte";
  import { isComposing } from "../../ui/overlay/keyboard";

  interface Props {
    query: string;
    // Đang có chữ để tìm.
    active: boolean;
    found: number;
    // Số cảnh khớp đang bị lọc mất.
    hidden: number;
    types: readonly TlSceneType[];
    // Mã loại cảnh đang lọc; rỗng là mọi loại.
    type: string;
    ontype: (typeCode: string) => void;
    oninput: () => void;
    onnext: () => void;
    onunfilter: () => void;
  }

  let {
    query = $bindable(),
    active,
    found,
    hidden,
    types,
    type,
    ontype,
    oninput,
    onnext,
    onunfilter,
  }: Props = $props();

  const options = $derived([
    { value: "", label: t("timeline.scene.type_any") },
    ...types.map(({ type_code, name }) => ({ value: type_code, label: name })),
  ]);
  const count = $derived(
    !active
      ? ""
      : hidden > 0
        ? t("timeline.find.count_hidden", { count: found, hidden })
        : found > 0
          ? t("timeline.find.count", { count: found })
          : t("timeline.find.none"),
  );

  // Enter khi đang ghép chữ thuộc bộ gõ.
  function onkeydown(event: KeyboardEvent): void {
    if (event.key !== "Enter" || isComposing(event)) return;
    event.preventDefault();
    onnext();
  }
</script>

<div class="bar" role="search" data-scene-find>
  <input
    type="search"
    aria-label={t("timeline.find.label")}
    placeholder={t("timeline.find.label")}
    spellcheck="false"
    bind:value={query}
    {oninput}
    {onkeydown}
  />
  {#if types.length > 0}
    <Dropdown
      label={t("timeline.scene.type")}
      {options}
      value={type}
      onchange={ontype}
    />
  {/if}
  <span class="count" aria-live="polite" data-find-count>{count}</span>
  {#if found > 0}
    <Button
      label={t("timeline.find.next")}
      icon={down}
      iconOnly
      onclick={onnext}
    />
  {/if}
  {#if hidden > 0}
    <Button label={t("timeline.filter.clear")} onclick={onunfilter} />
  {/if}
</div>

{#snippet down()}
  <svg viewBox="0 0 24 24"><path d="M6 9l6 6 6-6" /></svg>
{/snippet}

<style>
  .bar {
    position: sticky;
    inset-block-start: 0;
    z-index: 1;
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-2);
    padding-block: var(--space-2);
    background: var(--color-bg);
  }

  input {
    box-sizing: border-box;
    flex: 0 1 calc(var(--space-6) * 8);
    min-inline-size: 0;
    block-size: var(--control-height);
    padding-inline: var(--space-3);
    border: var(--border-width) solid var(--color-control-line);
    border-radius: var(--radius-control);
    background: var(--color-paper);
    color: var(--color-text);
    font: inherit;
    font-size: var(--font-size-secondary);
  }

  input::placeholder {
    color: var(--color-text-muted);
  }

  input:focus-visible {
    outline: var(--focus-ring-width) solid var(--color-focus);
  }

  .count {
    color: var(--color-text-muted);
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
  }

  svg {
    inline-size: var(--space-4);
    block-size: var(--space-4);
    fill: none;
    stroke: currentColor;
    stroke-width: 1.8;
    stroke-linecap: round;
  }
</style>
