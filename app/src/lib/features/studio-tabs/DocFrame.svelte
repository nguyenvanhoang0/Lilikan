<!--
  Một khung soạn thảo: đầu khung (vai trò, tên, quyền sửa, thao tác) và thân bản thảo
  (phiếu P-B63; A0 `.frame`, A24 mục 3 cho ⋯ khung Phụ). Khung không giữ quyền sửa thì chỉ đọc.
-->
<script lang="ts">
  import type {
    DocContent,
    DocEditor as DocEditorApi,
  } from "../../editor/create-editor";
  import DocEditor from "../../editor/DocEditor.svelte";
  import { t } from "../../i18n/translate";
  import type { MenuItem } from "../../ui/overlay/menu";
  import MenuButton from "../../ui/overlay/MenuButton.svelte";
  import type { StudioDoc } from "./sources";
  import type { Frame } from "./tabs";

  interface Props {
    frame: Frame;
    doc: StudioDoc | undefined;
    editing: boolean;
    canSwap: boolean;
    // Liền khung và Một khung: quyền sửa báo bằng chấm ở đầu khung thay viền.
    flat: boolean;
    onmain: () => void;
    onedit: () => void;
    onswap: () => void;
    onclose: () => void;
    onchange: (content: DocContent) => void;
  }

  let {
    frame,
    doc,
    editing,
    canSwap,
    flat,
    onmain,
    onedit,
    onswap,
    onclose,
    onchange,
  }: Props = $props();

  let host = $state<{ docEditor(): DocEditorApi | null }>();
  const role = $derived(t(`studio_tabs.frame.role_${frame.role}`));

  // Đổi trên editor đang mở, không dựng lại, nên lịch sử hoàn tác còn nguyên.
  $effect(() => {
    host?.docEditor()?.editor.setEditable(editing, false);
  });

  const menu = $derived<readonly MenuItem[]>([
    {
      id: "main",
      label: t("studio_tabs.frame.make_main"),
      shortcut: t("studio_tabs.key.make_main"),
    },
    { id: "swap", label: t("studio_tabs.frame.swap"), disabled: !canSwap },
    // Còn lại: tách cửa sổ riêng nằm ngoài P-B63.
    { id: "detach", label: t("studio_tabs.frame.detach"), disabled: true },
    { id: "close", label: t("studio_tabs.frame.close_side") },
  ]);

  function onMenu(id: string): void {
    if (id === "main") onmain();
    else if (id === "swap") onswap();
    else if (id === "close") onclose();
  }
</script>

<section
  class="frame"
  class:flat
  data-editing={editing}
  data-role={frame.role}
  aria-label={t(
    editing
      ? "studio_tabs.frame.editing_name"
      : "studio_tabs.frame.read_only_name",
    { role, doc: frame.label },
  )}
>
  <header>
    {#if editing && flat}<span class="dot" aria-hidden="true"></span>{/if}
    <span class="role">{role}</span>
    <span class="name" title={frame.label}>{frame.label}</span>
    <span class="state" class:on={editing}>
      {t(editing ? "studio_tabs.frame.editing" : "studio_tabs.frame.read_only")}
    </span>
    <span class="actions">
      {#if frame.role === "side"}
        <button
          type="button"
          class="link"
          title={t("studio_tabs.frame.make_main_hint")}
          onclick={onmain}
        >
          {t("studio_tabs.frame.make_main")}
        </button>
      {/if}
      {#if frame.role !== "doc" && !editing}
        <button
          type="button"
          class="link"
          title={t("studio_tabs.frame.take_edit_hint")}
          onclick={onedit}
        >
          {t("studio_tabs.frame.take_edit")}
        </button>
      {/if}
      {#if frame.role !== "main" && !editing}
        <!-- Còn lại: khung nhận mở nhanh nằm ngoài P-B63. -->
        <button
          type="button"
          disabled
          aria-label={t("studio_tabs.frame.quick")}
          title={t("studio_tabs.frame.quick")}
        >
          ⇥
        </button>
      {/if}
      {#if canSwap}
        {@const label = t("studio_tabs.frame.swap_hint", { doc: frame.label })}
        <button type="button" aria-label={label} title={label} onclick={onswap}>
          ⇆
        </button>
      {/if}
      {#if frame.role === "side"}
        <MenuButton
          items={menu}
          label={t("studio_tabs.frame.menu", { doc: frame.label })}
          onselect={onMenu}
        >
          ⋯
        </MenuButton>
      {/if}
      <button
        type="button"
        aria-label={t("studio_tabs.frame.close", { doc: frame.label })}
        title={t("studio_tabs.frame.close", { doc: frame.label })}
        onclick={onclose}
      >
        ×
      </button>
    </span>
  </header>
  <!-- svelte-ignore a11y_no_noninteractive_tabindex (Khung chỉ đọc cần nhận tiêu điểm để cuộn bằng phím và nhận Ctrl+Shift+M, Ctrl+Shift+E.) -->
  <div
    class="body"
    role="group"
    aria-label={t("studio_tabs.frame.content", { doc: frame.label })}
    tabindex={editing ? -1 : 0}
    data-frame-body
  >
    {#if doc}
      <div class="paper">
        <p class="kicker">{doc.kicker}</p>
        <h2>{frame.title}</h2>
        <DocEditor
          bind:this={host}
          content={doc.content}
          label={frame.label}
          lang={doc.lang}
          onChange={onchange}
        />
      </div>
    {/if}
  </div>
</section>

<style>
  .frame {
    position: relative;
    display: flex;
    flex-direction: column;
    height: 100%;
    box-sizing: border-box;
    overflow: hidden;
    background: var(--color-paper);
    border: var(--border-width) solid var(--color-line);
    border-radius: var(--radius-paper);
    box-shadow: var(--shadow-paper);
    color: var(--color-text);
    font-family: var(--font-ui);
  }

  .frame.flat {
    border: 0;
    border-radius: 0;
    box-shadow: none;
  }

  .frame[data-editing="true"]:not(.flat) {
    outline: var(--focus-ring-width) solid var(--color-accent);
    outline-offset: calc(-1 * var(--focus-ring-width));
  }

  header {
    flex: none;
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-1) var(--space-2);
    min-height: var(--frame-header-height);
    padding: var(--space-1) var(--space-2) var(--space-1) var(--space-3);
    box-sizing: border-box;
    border-bottom: var(--border-width) solid var(--color-line);
  }

  .dot {
    flex: none;
    width: var(--space-2);
    height: var(--space-2);
    border-radius: 50%;
    background: var(--color-accent);
  }

  .role {
    flex: none;
    padding: 0 var(--space-2);
    border: var(--border-width) solid transparent;
    border-radius: var(--radius-pill);
    background: var(--color-selected);
    font-size: var(--font-size-label);
    line-height: var(--line-height-label);
    font-weight: var(--font-weight-strong);
  }

  .frame[data-role="main"] .role {
    background: var(--color-accent);
    color: var(--color-on-accent);
  }

  .frame[data-role="side"] .role {
    border-color: var(--color-text);
    background: transparent;
  }

  .name {
    flex: 1 1 80px;
    min-width: 80px;
    overflow: hidden;
    font-size: var(--font-size-secondary);
    font-weight: var(--font-weight-strong);
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .state {
    flex: none;
    color: var(--color-text-muted);
    font-size: var(--font-size-label);
  }

  .state.on {
    color: var(--color-accent);
  }

  .actions {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: flex-end;
    gap: calc(var(--space-1) / 2);
    margin-left: auto;
  }

  .actions > button,
  .actions :global(.trigger) {
    min-width: var(--compact-control);
    height: var(--compact-control);
    padding: 0 var(--space-2);
    border: 0;
    border-radius: var(--radius-control);
    background: transparent;
    color: var(--color-text-muted);
    font: inherit;
    font-size: var(--font-size-label);
    white-space: nowrap;
    cursor: pointer;
  }

  .actions > button:hover:not(:disabled),
  .actions :global(.trigger:hover) {
    background: var(--color-selected);
    color: var(--color-text);
  }

  .actions > button:focus-visible {
    outline: var(--focus-ring-width) solid var(--color-focus);
    outline-offset: calc(-1 * var(--focus-ring-width));
  }

  .actions > button:disabled {
    opacity: 0.5;
    cursor: default;
  }

  .link {
    text-decoration: underline;
    text-underline-offset: 3px;
  }

  .body {
    flex: 1;
    min-height: 0;
    overflow: auto;
    padding: var(--space-5) var(--space-5) var(--space-4);
  }

  .body:focus-visible {
    outline: var(--focus-ring-width) solid var(--color-focus);
    outline-offset: calc(-1 * var(--focus-ring-width));
  }

  .paper {
    max-width: var(--paper-max-width);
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
