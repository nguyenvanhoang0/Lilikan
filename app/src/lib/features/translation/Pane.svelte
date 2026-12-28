<!-- Một khung của màn Đối chiếu bản dịch: đầu khung, phần phụ dưới đầu khung và thân cuộn riêng (phiếu P-B86;
     M07 mục Đối chiếu, A26 `.vcol`). -->
<script lang="ts">
  import type { Snippet } from "svelte";
  import type {
    DocContent,
    DocEditor as DocEditorApi,
  } from "../../editor/create-editor";
  import DocEditor from "../../editor/DocEditor.svelte";
  import { t } from "../../i18n/translate";

  interface Props {
    // Tên truy cập của khung, đã dịch.
    label: string;
    name: string;
    meta: string;
    lang: string;
    kicker?: string;
    title: string;
    content: DocContent;
    editable: boolean;
    onchange?: (content: DocContent) => void;
    actions: Snippet;
    notes?: Snippet;
  }

  let {
    label,
    name,
    meta,
    lang,
    kicker,
    title,
    content,
    editable,
    onchange,
    actions,
    notes,
  }: Props = $props();

  let host = $state<{ docEditor(): DocEditorApi | null }>();
  let body = $state<HTMLElement>();

  // Đổi trên editor đang mở, không dựng lại, nên lịch sử hoàn tác còn nguyên.
  $effect(() => {
    host?.docEditor()?.editor.setEditable(editable, false);
  });

  export function focusContent(): void {
    if (editable) host?.docEditor()?.focus();
    else body?.focus();
  }
</script>

<section class="pane" aria-label={label}>
  <header>
    <span class="heading">
      <strong>{name}</strong>
      <span class="meta">{meta}</span>
    </span>
    <span class="state" class:on={editable}>
      <svg viewBox="0 0 24 24" aria-hidden="true">
        {#if editable}
          <path d="m4 20 5-1 11-11-4-4L5 15l-1 5ZM14 6l4 4" />
        {:else}
          <rect x="5" y="11" width="14" height="9" rx="2" />
          <path d="M8 11V8a4 4 0 0 1 8 0v3" />
        {/if}
      </svg>
      {t(
        editable ? "translation.frame.editing" : "translation.frame.read_only",
      )}
    </span>
    {@render actions()}
  </header>
  {#if notes}
    <div class="notes">{@render notes()}</div>
  {/if}
  <!-- svelte-ignore a11y_no_noninteractive_tabindex (Khung chỉ đọc cần nhận focus để cuộn bằng phím.) -->
  <div
    class="body"
    role="group"
    aria-label={t("translation.frame.body", { name })}
    tabindex={editable ? -1 : 0}
    bind:this={body}
  >
    <div class="paper" {lang}>
      {#if kicker}<p class="kicker" lang="vi">{kicker}</p>{/if}
      <h2>{title}</h2>
      <DocEditor
        bind:this={host}
        {content}
        label={name}
        {lang}
        onChange={onchange}
      />
    </div>
  </div>
</section>

<style>
  .pane {
    display: flex;
    flex-direction: column;
    block-size: 100%;
    box-sizing: border-box;
    overflow: hidden;
    border: var(--border-width) solid var(--color-line);
    border-radius: var(--radius-control);
    background: var(--color-paper);
    color: var(--color-text);
    font-family: var(--font-ui);
  }

  header {
    display: flex;
    flex: none;
    align-items: center;
    gap: var(--space-3);
    padding: var(--space-2) var(--space-3);
    border-block-end: var(--border-width) solid var(--color-line);
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
  }

  .heading {
    flex: 1;
    min-inline-size: 0;
  }

  .meta,
  .state {
    color: var(--color-text-muted);
  }

  .state {
    display: inline-flex;
    flex: none;
    align-items: center;
    gap: var(--space-1);
  }

  .state.on {
    color: var(--color-accent);
    font-weight: var(--font-weight-strong);
  }

  svg {
    inline-size: var(--space-3);
    block-size: var(--space-3);
    fill: none;
    stroke: currentColor;
    stroke-width: 1.7;
    stroke-linecap: round;
    stroke-linejoin: round;
  }

  .notes {
    display: flex;
    flex: none;
    flex-direction: column;
    gap: var(--space-2);
    padding: var(--space-2) var(--space-3);
    border-block-end: var(--border-width) solid var(--color-line);
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
  }

  .body {
    flex: 1;
    min-block-size: 0;
    overflow: auto;
    overscroll-behavior: contain;
    padding: var(--space-4);
  }

  .body:focus-visible {
    outline: var(--focus-ring-width) solid var(--color-focus);
    outline-offset: calc(-1 * var(--focus-ring-width));
  }

  .paper {
    max-inline-size: var(--paper-max-width);
    margin: 0 auto;
  }

  .kicker {
    margin: 0 0 var(--space-1);
    color: var(--color-text-muted);
    font-size: var(--kicker-size);
    letter-spacing: var(--kicker-tracking);
    text-transform: uppercase;
  }

  h2 {
    margin: 0 0 var(--space-4);
    font-family: var(--font-writing);
    font-size: var(--paper-title-size);
    font-weight: var(--paper-title-weight);
    letter-spacing: var(--paper-title-tracking);
    line-height: 1.2;
  }
</style>
