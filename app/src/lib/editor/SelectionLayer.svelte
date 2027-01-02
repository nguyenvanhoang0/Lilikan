<!--
  Lệnh cho vùng chọn của một khung viết (phiếu P-F03; T2 §3, §4): thanh nổi và menu chuột phải gọi cùng lệnh, cùng điều
  kiện với thanh định dạng; mô-đun cắm thêm lệnh qua `commands`. Khung chỉ đọc chỉ có Chép.
  Thanh ẩn khi thanh Tìm mở, khi đang ghép chữ, đang kéo chuột, hoặc khi focus ra ngoài khung chứa bài.
-->
<script lang="ts">
  import type { Editor } from "@tiptap/core";
  import { Selection } from "@tiptap/pm/state";
  import { untrack } from "svelte";
  import { t } from "../i18n/translate";
  import { nextIndex } from "../ui/basic/roving";
  import ContextMenu from "../ui/overlay/ContextMenu.svelte";
  import Floating from "../ui/overlay/Floating.svelte";
  import { isComposing } from "../ui/overlay/keyboard";
  import type { MenuItem, MenuStart } from "../ui/overlay/menu";
  import { pointBox, type Box } from "../ui/overlay/placement";
  import { copySelection, pasteClipboard } from "./clipboard";
  import type { DocEditor } from "./create-editor";
  import {
    bracketGroup,
    FORMAT_ICONS,
    groupsOf,
    isToolDisabled,
    type FormatEntry,
  } from "./format-items";
  import { followFormat } from "./format-state.svelte";
  import FormatMenu from "./FormatMenu.svelte";
  import {
    selectedText,
    settleSelection,
    trustCaretKey,
    type SelectionCommand,
    type TextRange,
  } from "./selection";
  import SelectionBar from "./SelectionBar.svelte";

  interface Props {
    // Nơi dùng dựng lớp mới cho mỗi trình soạn.
    docEditor: DocEditor;
    // Khung định vị chứa bài.
    area: HTMLElement | undefined;
    // Khung đang giữ quyền sửa.
    editable: boolean;
    // Thanh Tìm đang mở.
    finding: boolean;
    commands: readonly SelectionCommand[];
    // Hệ thống từ chối clipboard.
    onrefused: (action: "copy" | "paste") => void;
  }

  let { docEditor, area, editable, finding, commands, onrefused }: Props =
    $props();

  const MARKS = ["bold", "italic"] as const;

  const id = $props.id();
  const editor = $derived<Editor>(docEditor.editor);
  const format = followFormat(() => docEditor);

  let selection = $state.raw<TextRange | null>(null);
  // Khoảng trắng bôi được và chép được, nhưng không có gì để định dạng.
  let empty = $state(true);
  let composing = $state(false);
  // Đang kéo chuột thì chưa hiện thanh nổi, để nó không chắn đường kéo.
  let dragging = $state(false);
  let dismissed = $state(false);
  // Focus ở ngoài khung chứa bài.
  let outside = $state(false);
  // Khung chỉ đọc không nhận focus: xét vùng chọn của trang còn nằm trong bài không.
  let released = $state(false);
  let contextOpen = $state(false);
  let brackets = $state<{ start: MenuStart | null } | null>(null);
  let bar = $state<HTMLElement>();
  let active = $state<string>(MARKS[0]);

  const holding = $derived(commands.some((command) => command.holding));
  const barOpen = $derived(
    selection !== null &&
      !dismissed &&
      !contextOpen &&
      (holding ||
        (!composing &&
          !dragging &&
          !finding &&
          (editable ? !outside : !released))),
  );
  const frameBody = $derived(
    area?.closest<HTMLElement>("[data-frame-body]") ?? area,
  );
  const locked = $derived(isToolDisabled("bold", format.current));

  $effect(() => {
    const current = editor;
    return untrack(() => {
      const { dom } = current.view;
      const read = () => {
        if (holding) return;
        selection = selectedText(current.state);
        empty = current.state.selection.empty;
        dismissed = false;
      };
      const compose = () => {
        composing = true;
      };
      const settle = () => {
        composing = false;
      };
      const press = ({ key }: KeyboardEvent) => {
        trustCaretKey(current.view, key);
      };
      read();
      current.on("selectionUpdate", read);
      dom.addEventListener("compositionstart", compose);
      dom.addEventListener("compositionend", settle);
      dom.addEventListener("keydown", press);
      return () => {
        current.off("selectionUpdate", read);
        dom.removeEventListener("compositionstart", compose);
        dom.removeEventListener("compositionend", settle);
        dom.removeEventListener("keydown", press);
      };
    });
  });

  // Đóng thanh nổi nếu đang hiện; trả `false` khi không có gì để đóng (Esc khi Tập trung, P-E87).
  export function dismiss(): boolean {
    if (!barOpen || holding) return false;
    const focused = bar?.contains(bar.ownerDocument.activeElement) === true;
    dismissed = true;
    if (editable || focused) focusText();
    return true;
  }

  $effect(() => {
    if (!barOpen) brackets = null;
  });

  function onselectionchange(): void {
    if (editable || editor.isDestroyed) return;
    const { dom } = editor.view;
    const chosen = dom.ownerDocument.getSelection();
    released =
      !chosen ||
      chosen.isCollapsed ||
      !dom.contains(chosen.anchorNode) ||
      !dom.contains(chosen.focusNode);
    // Bôi lại đúng chỗ cũ thì trình soạn không báo gì: thanh vẫn phải hiện lại.
    if (released) dismissed = false;
  }

  function onfocusin({ target }: FocusEvent): void {
    const frame = area?.closest("[data-frame]") ?? area;
    outside = target instanceof Node && frame?.contains(target) !== true;
  }

  // Thanh nổi và hộp của lệnh cũng nằm trong khung viết: bấm vào đó không phải là kéo chọn chữ.
  function onpointerdown({ target }: PointerEvent): void {
    dragging =
      !holding &&
      target instanceof Element &&
      area?.contains(target) === true &&
      target.closest("[data-selection-bar]") === null;
  }

  function focusText(): void {
    if (editable) editor.view.focus();
    else frameBody?.focus({ preventScroll: true });
  }

  function onkeydown(event: KeyboardEvent): void {
    if (event.key !== "Escape" || isComposing(event)) return;
    if (!event.defaultPrevented && dismiss()) event.preventDefault();
  }

  // ---------- thanh nổi ----------

  const slots = $derived<readonly string[]>(
    editable
      ? [...MARKS, "brackets", ...commands.map((command) => command.id)]
      : ["copy"],
  );
  const tabStop = $derived(slots.includes(active) ? active : slots[0]);
  const slotButton = (slot: string) =>
    bar?.querySelector<HTMLButtonElement>(`[data-slot="${slot}"]`) ?? undefined;

  const markEntry = (mark: (typeof MARKS)[number]) =>
    groupsOf(mark, format.current)[0].entries[0];

  function apply(entry: FormatEntry, keyboard: boolean): void {
    if (entry.command && !entry.disabled)
      docEditor.format.run(entry.command, !keyboard);
  }

  function chooseBracket(entry: FormatEntry, keyboard: boolean): void {
    brackets = null;
    // Menu đóng làm mất mục đang có focus: trả về nút mở trước khi lệnh chạy.
    if (keyboard) slotButton("brackets")?.focus();
    apply(entry, keyboard);
  }

  function copy(action: "copy" | "cut"): void {
    if (!copySelection(editor, action)) onrefused("copy");
  }

  function barKeys(event: KeyboardEvent): void {
    if (isComposing(event) || event.ctrlKey || event.altKey || event.metaKey)
      return;
    const slot = (event.target as Element).closest<HTMLElement>("[data-slot]")
      ?.dataset.slot;
    if (slot === undefined) return;
    if (
      slot === "brackets" &&
      !locked &&
      (event.key === "ArrowDown" || event.key === "ArrowUp")
    )
      brackets = { start: event.key === "ArrowDown" ? "first" : "last" };
    else {
      const next = nextIndex(
        event.key,
        slots.indexOf(slot),
        slots.length,
        "horizontal",
      );
      if (next === null) return;
      active = slots[next];
      slotButton(active)?.focus();
    }
    event.preventDefault();
  }

  // ---------- menu chuột phải ----------

  const asItem = (entry: FormatEntry): MenuItem => ({
    id: entry.id,
    label: entry.label,
    shortcut: entry.key,
    checked: entry.checked,
    disabled: entry.disabled,
  });
  const bracketEntries = $derived(
    bracketGroup(locked || selection === null).entries,
  );
  const items = $derived.by((): MenuItem[] => {
    const copyItem = {
      id: "copy",
      label: t("studio.selection.copy"),
      shortcut: t("studio.selection.copy_key"),
      disabled: empty,
    };
    if (!editable) return [copyItem];
    return [
      {
        ...copyItem,
        id: "cut",
        label: t("studio.selection.cut"),
        shortcut: t("studio.selection.cut_key"),
        disabled: copyItem.disabled || locked,
      },
      copyItem,
      {
        id: "paste",
        label: t("studio.selection.paste"),
        shortcut: t("studio.selection.paste_key"),
        disabled: locked,
      },
      ...MARKS.map((mark, index) => ({
        ...asItem(markEntry(mark)),
        separatorBefore: index === 0,
      })),
      ...bracketEntries.map((entry, index) => ({
        ...asItem(entry),
        // Tiêu đề nhóm đã tự kẻ vạch ngăn.
        heading: index === 0 ? t("studio.selection.brackets") : undefined,
      })),
      ...commands.map((command, index) => ({
        id: command.id,
        label: command.label,
        disabled: selection === null,
        separatorBefore: index === 0,
      })),
    ];
  });

  function locate(event: MouseEvent | KeyboardEvent): Box | null {
    const { view } = editor;
    const { target } = event;
    if (!(target instanceof Node)) return null;
    const inText = view.dom.contains(target);
    const byKey = event.type === "keydown";
    if (!inText && !(byKey && !editable && target === frameBody)) return null;
    settleSelection(view.dom.ownerDocument);
    if (!byKey) {
      const { clientX, clientY } = event as MouseEvent;
      if (!view.composing) placeCaret(clientX, clientY);
      return pointBox(clientX, clientY);
    }
    const { left, top, bottom } = view.coordsAtPos(view.state.selection.head);
    return { left, top, width: 0, height: bottom - top };
  }

  // Bấm ngoài vùng chọn thì con trỏ tới chỗ bấm. Trình duyệt cũng dời, nhưng trình soạn chưa kịp biết khi menu lấy focus.
  function placeCaret(left: number, top: number): void {
    const { view } = editor;
    const { selection: chosen, doc, tr } = view.state;
    const at = view.posAtCoords({ left, top })?.pos;
    if (at === undefined) return;
    if (!chosen.empty && at >= chosen.from && at <= chosen.to) return;
    view.dispatch(tr.setSelection(Selection.near(doc.resolve(at))));
  }

  async function paste(): Promise<void> {
    if (!(await pasteClipboard(editor))) onrefused("paste");
  }

  function choose(chosen: string): void {
    if (chosen === "cut" || chosen === "copy") return copy(chosen);
    if (chosen === "paste") return void paste();
    const command = commands.find((item) => item.id === chosen);
    if (command) {
      // Hộp của lệnh trả focus về vùng viết; thanh nổi không mở lên trên hộp.
      dismissed = true;
      return command.run(editor.view.dom);
    }
    const entry = [...MARKS.map(markEntry), ...bracketEntries].find(
      (item) => item.id === chosen,
    );
    if (entry) apply(entry, false);
  }
</script>

<svelte:window
  {onpointerdown}
  {onkeydown}
  onpointerup={() => (dragging = false)}
  onpointercancel={() => (dragging = false)}
/>
<svelte:document {onselectionchange} {onfocusin} />

{#snippet icon(path: string)}
  <svg viewBox="0 0 24 24" aria-hidden="true"><path d={path} /></svg>
{/snippet}

<SelectionBar
  open={barOpen}
  {area}
  view={editor.view}
  from={selection?.from ?? 0}
  to={selection?.to ?? 0}
  ondismiss={() => {
    if (!holding) dismissed = true;
  }}
>
  <!-- Khung chỉ nghe phím của các nút bên trong; vai `toolbar` ở lớp nổi. -->
  <!-- svelte-ignore a11y_no_static_element_interactions -->
  <div class="buttons" bind:this={bar} onkeydown={barKeys}>
    {#if editable}
      {#each MARKS as mark (mark)}
        {@const entry = markEntry(mark)}
        <button
          type="button"
          data-slot={mark}
          aria-label={entry.label}
          title={t("studio.format.tip", {
            label: entry.label,
            key: entry.key ?? "",
          })}
          aria-pressed={entry.checked}
          aria-disabled={entry.disabled ? "true" : undefined}
          tabindex={mark === tabStop ? 0 : -1}
          onfocus={() => (active = mark)}
          onclick={(event) => apply(entry, event.detail === 0)}
        >
          {@render icon(FORMAT_ICONS[mark])}
        </button>
      {/each}
      <button
        type="button"
        data-slot="brackets"
        aria-label={t("studio.selection.brackets")}
        title={t("studio.selection.brackets_tip")}
        aria-haspopup="menu"
        aria-expanded={brackets !== null}
        aria-controls={brackets ? `${id}-brackets` : undefined}
        aria-disabled={locked ? "true" : undefined}
        tabindex={tabStop === "brackets" ? 0 : -1}
        onfocus={() => (active = "brackets")}
        onclick={(event) => {
          if (locked) return;
          brackets = brackets
            ? null
            : { start: event.detail === 0 ? "first" : null };
        }}
      >
        {@render icon(FORMAT_ICONS.brackets)}
        <span class="caret" aria-hidden="true">▾</span>
      </button>
      {#each commands as command, index (command.id)}
        {#if index === 0}
          <span class="separator" aria-hidden="true"></span>
        {/if}
        <button
          type="button"
          data-slot={command.id}
          tabindex={command.id === tabStop ? 0 : -1}
          onfocus={() => (active = command.id)}
          onclick={(event) => {
            // Bấm chuột vào lớp nổi không chuyển focus; đưa vào nút để hộp trả focus về đúng nút đã mở.
            event.currentTarget.focus();
            command.run(event.currentTarget);
          }}
        >
          {command.label}
        </button>
      {/each}
    {:else}
      <button
        type="button"
        data-slot="copy"
        title={t("studio.format.tip", {
          label: t("studio.selection.copy"),
          key: t("studio.selection.copy_key"),
        })}
        onclick={() => copy("copy")}
      >
        {t("studio.selection.copy")}
      </button>
    {/if}
  </div>
  {#if brackets}
    <Floating
      open
      id={`${id}-brackets`}
      anchor={slotButton("brackets")}
      returnFocus={undefined}
      onDismiss={() => (brackets = null)}
    >
      <FormatMenu
        groups={[bracketGroup(locked)]}
        label={t("studio.selection.brackets")}
        start={brackets.start}
        onselect={chooseBracket}
        onclose={(returnFocus: boolean) => {
          const trigger = slotButton("brackets");
          brackets = null;
          if (returnFocus) trigger?.focus();
        }}
      />
    </Floating>
  {/if}
</SelectionBar>

<ContextMenu
  target={frameBody}
  {items}
  label={t("studio.selection.menu")}
  {locate}
  bind:open={contextOpen}
  onselect={choose}
/>

<style>
  .buttons {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-1);
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
  }

  .separator {
    inline-size: var(--border-width);
    block-size: var(--space-5);
    background: var(--color-line);
  }

  button {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    gap: var(--space-1);
    box-sizing: border-box;
    min-inline-size: calc(var(--space-6) + var(--space-2));
    block-size: calc(var(--space-6) + var(--space-2));
    padding: 0 var(--space-2);
    border: 0;
    border-radius: var(--radius-control);
    background: transparent;
    color: inherit;
    font: inherit;
    white-space: nowrap;
    cursor: pointer;
  }

  button:hover,
  button[aria-expanded="true"] {
    background: var(--color-selected);
  }

  button[aria-pressed="true"] {
    background: var(--color-accent);
    color: var(--color-on-accent);
  }

  button[aria-disabled="true"] {
    opacity: 0.42;
    cursor: default;
  }

  button:focus-visible {
    outline: var(--focus-ring-width) solid var(--color-focus);
    outline-offset: calc(-1 * var(--focus-ring-width));
  }

  button[aria-pressed="true"]:focus-visible {
    outline-color: var(--color-on-accent);
    outline-offset: calc(-2 * var(--focus-ring-width));
  }

  svg {
    flex: none;
    inline-size: var(--space-4);
    block-size: var(--space-4);
    fill: none;
    stroke: currentColor;
    stroke-width: 1.7;
    stroke-linecap: round;
    stroke-linejoin: round;
  }

  .caret {
    color: var(--color-text-muted);
    font-size: var(--font-size-label);
  }

  @media (forced-colors: active) {
    button[aria-pressed="true"] {
      forced-color-adjust: none;
      background: Highlight;
      color: HighlightText;
    }

    button[aria-pressed="true"]:focus-visible {
      outline-color: HighlightText;
    }
  }
</style>
