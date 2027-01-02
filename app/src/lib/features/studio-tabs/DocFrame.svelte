<!--
  Một khung soạn thảo: đầu khung (vai trò, tên, quyền sửa, thao tác) và thân do nơi dùng đưa vào
  (phiếu P-B63; A0 `.frame`, A24 mục 3 cho ⋯ khung Phụ). Khung không giữ quyền sửa thì chỉ đọc.
-->
<script lang="ts">
  import { iconTip } from "../../ui/overlay/icon-tip.svelte";
  import type { Snippet } from "svelte";
  import { t } from "../../i18n/translate";
  import type { MenuItem } from "../../ui/overlay/menu";
  import MenuButton from "../../ui/overlay/MenuButton.svelte";
  import { splitSnapshot } from "./labels";
  import { isWritable, type Frame } from "./tabs";
  import LineGlyph from "../../ui/basic/LineGlyph.svelte";

  interface Props {
    frame: Frame;
    editing: boolean;
    shown: boolean;
    body: Snippet<[Frame, boolean, boolean]>;
    foot?: Snippet<[Frame]>;
    commands?: Snippet<[Frame]>;
    // Khung duy nhất của tab: bản cũ đứng một mình thì không phải khung Phụ của bài nào (P-F69).
    alone: boolean;
    // Ẩn đầu khung: chỉ có một khung thì đầu trang đã nói đủ (P-B95).
    bare: boolean;
    // Kho chỉ đọc: không khung nào nhận được quyền sửa.
    readOnly: boolean;
    // Bài hiện bản khác với bản đang viết: chọn bản để viết ở dải báo, không nhận quyền sửa tại đây (phiếu P-F46).
    behind?: boolean;
    canSwap: boolean;
    // Liền khung và Một khung: quyền sửa báo bằng chấm ở đầu khung thay viền.
    flat: boolean;
    // Vùng khung chỉ còn một ô: khung là một tờ giấy đứng giữa nền bàn (P-F01, Phần 2).
    single: boolean;
    onmain: () => void;
    onedit: () => void;
    onswap: () => void;
    onclose: () => void;
  }

  let {
    frame,
    editing,
    shown,
    body,
    foot,
    commands,
    alone,
    bare,
    readOnly,
    behind = false,
    canSwap,
    flat,
    single,
    onmain,
    onedit,
    onswap,
    onclose,
  }: Props = $props();

  // Khung vẫn chiếm cả ô để bấm và lăn chuột ở nền bàn hai bên tới được bài; chỉ tờ giấy vẽ hẹp lại. Độ rộng giấy do
  // CSS tính, ở đây chỉ đo phần bàn để đầu khung và dải báo nằm trong giấy.
  let frameWidth = $state(0);
  let sheetWidth = $state(0);
  const desk = $derived(
    single && sheetWidth > 0 ? Math.max(0, (frameWidth - sheetWidth) / 2) : 0,
  );

  // Nút mờ nói lý do thay cho việc nó làm; tên nút giữ nguyên để trình đọc màn hình đọc cả hai.
  const hintFor = (hint: string) =>
    t(readOnly ? "studio_tabs.frame.vault_read_only" : hint);

  const role = $derived(t(`studio_tabs.frame.role_${frame.role}`));
  const writable = $derived(isWritable(frame));
  const unnamedRole = $derived(alone && frame.snapshot !== undefined);

  const [head, tail, note] = $derived(
    splitSnapshot(frame.label, frame.snapshot),
  );
  const comparing = $derived(Boolean(frame.snapshot?.compareWith));

  const menu = $derived<readonly MenuItem[]>([
    {
      id: "main",
      label: t("studio_tabs.frame.make_main"),
      shortcut: t("studio_tabs.key.make_main"),
      detail: readOnly ? t("studio_tabs.frame.vault_read_only") : undefined,
      disabled: readOnly,
    },
    { id: "swap", label: t("studio_tabs.frame.swap"), disabled: !canSwap },
    // Còn lại: «Tách cửa sổ» của A24 mục 3 chưa có phiếu làm. Mục luôn mờ chỉ làm tác giả tìm cách bật, nên chưa hiện
    // (phiếu P-F10).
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
  class:single
  style:--desk={`${desk}px`}
  bind:clientWidth={frameWidth}
  data-editing={editing}
  data-role={frame.role}
  aria-label={t(
    editing
      ? "studio_tabs.frame.editing_name"
      : unnamedRole
        ? "studio_tabs.frame.read_only_alone"
        : "studio_tabs.frame.read_only_name",
    { role, doc: frame.label },
  )}
>
  {#if single}
    <div class="sheet" data-sheet bind:offsetWidth={sheetWidth}></div>
  {/if}
  <header hidden={bare}>
    {#if editing && flat}<span class="dot" aria-hidden="true"></span>{/if}
    {#if !unnamedRole}<span class="role">{role}</span>{/if}
    <span
      class="name"
      class:kept={tail !== ""}
      class:noted={note !== ""}
      title={frame.label}
    >
      <span class="head">{head}</span>{#if tail}<span class="tail">
          {tail}
        </span>{/if}{#if note}<span class="note">{note}</span>{/if}
    </span>
    <span class="state" class:on={editing}>
      {t(editing ? "studio_tabs.frame.editing" : "studio_tabs.frame.read_only")}
    </span>
    <span class="actions">
      {@render commands?.(frame)}
      {#if frame.role === "side" && writable}
        <button
          type="button"
          class="link"
          title={hintFor("studio_tabs.frame.make_main_hint")}
          disabled={readOnly}
          onclick={onmain}
        >
          {t("studio_tabs.frame.make_main")}
        </button>
      {/if}
      {#if writable && !editing && !behind}
        <button
          type="button"
          class="link"
          title={hintFor("studio_tabs.frame.take_edit_hint")}
          disabled={readOnly}
          onclick={onedit}
        >
          {t("studio_tabs.frame.take_edit")}
        </button>
      {/if}
      <!--
        Còn lại: ⇥ «Đặt làm khung nhận mở nhanh» của A0 chưa có phiếu làm, nên chưa hiện (phiếu P-F10).
        Chỗ của nó là trước ⇆, ở khung không phải khung Chính và không đang sửa.
      -->
      {#if canSwap}
        {@const label = t("studio_tabs.frame.swap_hint", { doc: frame.label })}
        <button
          type="button"
          aria-label={label}
          {@attach iconTip(label)}
          onclick={onswap}
        >
          ⇆
        </button>
      {/if}
      {#if frame.role === "side" && writable}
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
        {@attach iconTip(t("studio_tabs.frame.close", { doc: frame.label }))}
        onclick={onclose}
      >
        <LineGlyph shape="close" size={9} />
      </button>
    </span>
  </header>
  <!-- svelte-ignore a11y_no_noninteractive_tabindex (Khung chỉ đọc cần nhận tiêu điểm để cuộn bằng phím và nhận Ctrl+Shift+M, Ctrl+Shift+E.) -->
  <div
    class="body"
    class:comparing
    class:saved={frame.snapshot !== undefined}
    role="group"
    aria-label={t("studio_tabs.frame.content", { doc: frame.label })}
    tabindex={editing ? -1 : 0}
    data-frame-body
  >
    {@render body(frame, editing, shown)}
  </div>
  {@render foot?.(frame)}
</section>

<style>
  .frame {
    /* Lề của thân khung; vùng viết lấn hết lề này để bấm đâu trên giấy cũng tới bài (DocPane). */
    --frame-side: calc(var(--space-5) + var(--desk));
    --frame-end: var(--space-4);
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

  .frame.single {
    isolation: isolate;
    background: transparent;
  }

  /* `ch` tính theo phông của chính phần tử, nên tờ giấy mang phông và cỡ chữ của vùng viết. Đệm hai bên theo A0
     (76 + 64 px), chia đều. */
  .sheet {
    position: absolute;
    z-index: -1;
    inset-block: 0;
    inset-inline: 0;
    box-sizing: border-box;
    inline-size: 100%;
    max-inline-size: calc(
      var(--writing-measure) + var(--space-8) + var(--space-1) + 2 *
        var(--space-6) + 2 * var(--border-width)
    );
    margin-inline: auto;
    border: var(--border-width) solid var(--color-line);
    border-radius: var(--radius-paper);
    background: var(--color-paper);
    box-shadow: var(--shadow-paper);
    font-family: var(--font-writing);
    font-size: var(--font-size-writing);
  }

  .frame.single > header {
    margin-inline: calc(var(--desk) + var(--border-width));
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

  header[hidden] {
    display: none;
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
    display: flex;
    flex: 1 1 80px;
    min-width: 80px;
    font-size: var(--font-size-secondary);
    font-weight: var(--font-weight-strong);
    white-space: nowrap;
  }

  .head,
  .note {
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  /* Bề rộng tối thiểu là đúng phần số bản hay mốc: hai phần kia khai rộng 0 rồi giãn tới hết chữ của mình. */
  .name.kept {
    min-width: min-content;
  }

  .kept .head,
  .note {
    flex: 1 1 0;
    width: 0;
    max-width: max-content;
  }

  /* Có tên tác giả gõ thì hai phần co chia nhau chỗ: mỗi phần giữ vài chữ, thiếu chỗ thì các nút xuống dòng hai. */
  .noted .head,
  .note {
    width: 5em;
  }

  .tail {
    flex: none;
  }

  .tail,
  .note {
    white-space: pre;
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

  .actions > :global(button),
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

  .actions > :global(button:hover:not(:disabled)),
  .actions :global(.trigger:hover) {
    background: var(--color-selected);
    color: var(--color-text);
  }

  .actions > :global(button:focus-visible) {
    outline: var(--focus-ring-width) solid var(--color-focus);
    outline-offset: calc(-1 * var(--focus-ring-width));
  }

  .actions > :global(button:disabled) {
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
    padding: 0 var(--frame-side) var(--frame-end);
  }

  /* Luôn chừa chỗ thanh cuộn, và báo bề rộng chỗ đó để vùng viết giữ cột chữ ở giữa tờ giấy. Chừa cả hai bên thì
     dải bên trái bấm vào không tới bài. */
  .frame.single .body {
    --frame-gutter: var(--scrollbar-size);
    scrollbar-gutter: stable;
  }

  /* So sánh đặt hai bản cạnh nhau: lề hẹp để mỗi bản đủ `COMPARE_PANE_TEXT_MIN` (`layout.ts`). */
  .body.comparing {
    padding-inline: var(--space-4);
  }

  /* Khoảng trống đầu bài cuộn theo bài: đệm của khung cuộn sẽ đẩy thanh tìm dính xuống, chữ lọt lên phía trên. */
  .body::before {
    display: block;
    /* `--focus-lead`: chỗ trống tạm khi Tập trung ở đầu Chương (P-E87). */
    block-size: calc(var(--space-5) + var(--focus-lead, 0px));
    content: "";
  }

  /* Bản cũ và So sánh tự cuộn bên trong: khoảng trống này đẩy ra thanh cuộn thứ hai. */
  .body.saved::before {
    content: none;
  }

  .body:focus-visible {
    outline: var(--focus-ring-width) solid var(--color-focus);
    outline-offset: calc(-1 * var(--focus-ring-width));
  }

  @media (forced-colors: active) {
    .dot {
      forced-color-adjust: none;
      background: CanvasText;
    }
  }
</style>
