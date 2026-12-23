<!-- Trích dẫn một dòng, bấm mới mở (A23 §3). Đọc thẳng Tổng quan của hồ sơ gốc, không chép. -->
<script lang="ts">
  import { t } from "../../i18n/translate";
  import Button from "../../ui/basic/Button.svelte";
  import { docText, type WikiProfile } from "./profile";

  interface Props {
    source: WikiProfile;
    // Nhãn của hồ sơ gốc, đã ghép.
    types: string;
    onopen: () => void;
  }

  let { source, types, onopen }: Props = $props();

  const id = $props.id();
  let open = $state(false);
</script>

<div class="quote">
  <div class="line">
    <button
      type="button"
      aria-expanded={open}
      aria-controls={id}
      onclick={() => (open = !open)}
    >
      <span aria-hidden="true">{open ? "▾" : "▸"}</span>
      {types
        ? t("wiki_edit.quote_split", { title: source.title, types })
        : t("wiki_edit.quote", { title: source.title })}
    </button>
    <small>{t("wiki_edit.quote_edit_there")}</small>
  </div>
  <div {id} class="text" hidden={!open}>
    <p>{docText(source.bodies["overview"]) || t("wiki_edit.no_value")}</p>
    <Button label={t("wiki_edit.open_profile")} onclick={onopen} />
  </div>
</div>

<style>
  .line {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 0 var(--space-2);
  }

  small {
    color: var(--color-text-muted);
    font-size: var(--font-size-secondary);
  }

  button {
    display: flex;
    gap: var(--space-1);
    min-block-size: var(--space-5);
    padding: 0;
    border: 0;
    background: transparent;
    color: var(--color-accent);
    font: inherit;
    font-size: var(--font-size-secondary);
    font-weight: var(--font-weight-strong);
    text-align: start;
    cursor: pointer;
    scroll-margin-block-start: var(--bar-offset);
  }

  button:focus-visible {
    outline: var(--focus-ring-width) solid var(--color-focus);
    outline-offset: var(--focus-ring-width);
  }

  .text:not([hidden]) {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-3);
    margin-block-start: var(--space-1);
    padding: var(--space-1) var(--space-3);
    border-inline-start: 3px solid var(--color-accent);
    background: var(--color-bg);
    font-size: var(--font-size-secondary);
  }

  p {
    margin: 0;
  }
</style>
