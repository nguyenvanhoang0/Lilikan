<!-- Một cảnh trong danh sách (phiếu P-B70; A25 `.tsc`, cảnh dự kiến viền đứt theo A0). Menu mở bằng ⋯, chuột phải,
     Shift+F10. Bấm tên thì mở Chương tại cảnh, hoặc hộp Sửa với cảnh dự kiến (phiếu P-F26). -->
<script lang="ts">
  import { t } from "../../i18n/translate";
  import ContextMenu from "../../ui/overlay/ContextMenu.svelte";
  import Highlight from "../../ui/basic/Highlight.svelte";
  import { shownName } from "./labels";
  import MoreButton from "./MoreButton.svelte";
  import type { Range, SceneHit } from "./scene-find";
  import { isWritten, type BoardScene } from "./timeline";

  interface Props {
    scene: BoardScene;
    // Tên hiện trong dòng, kèm số khi cảnh đã có bản văn.
    name: string;
    // Tên loại ghi ở dòng phụ; rỗng thì bỏ.
    type: string;
    writable: boolean;
    // Timeline độc lập không gọi cảnh nào là dự kiến (phiếu P-F27).
    standalone: boolean;
    // Chữ cho biết cảnh thuộc Arc đang tô; rỗng khi không thuộc.
    mark: string;
    // Bấm tên cảnh; thiếu thì tên chỉ để đọc.
    onopen?: () => void;
    onedit: () => void;
    onarchive: () => void;
    // Xếp lại cảnh dự kiến (phiếu P-F27). Thiếu cả nhóm thì menu không có các mục đó; thiếu riêng một hướng thì mục
    // ấy mờ, vì cảnh đã ở đầu, ở cuối, hoặc không có nơi nào khác.
    order?: {
      readonly up?: () => void;
      readonly down?: () => void;
      // null là Timeline không có nơi nào để chuyển.
      readonly move?: (() => void) | null;
    };
    onarcs?: () => void;
    // Chỗ khớp với ô «Tìm cảnh», và cảnh mà Enter vừa tới (phiếu P-F82).
    hit?: SceneHit;
    current?: boolean;
    // Chọn nhiều cảnh: trả `true` khi cú bấm hay phím thuộc việc chọn. Thiếu thì dòng không chọn được.
    selected?: boolean;
    onpick?: (event: MouseEvent | KeyboardEvent) => boolean;
  }

  let {
    scene,
    name,
    type,
    writable,
    standalone,
    mark,
    onopen,
    onedit,
    onarchive,
    order,
    onarcs,
    hit,
    current = false,
    selected = false,
    onpick,
  }: Props = $props();

  let row = $state<HTMLElement>();

  const label = $derived(
    t("timeline.scene.menu", { name: shownName(scene.title) }),
  );
  const detail = $derived([type, scene.summary].filter(Boolean).join(" · "));
  const planned = $derived(!isWritten(scene) && !standalone);
  const commands = $derived<Record<string, (() => void) | undefined>>({
    edit: onedit,
    up: order?.up,
    down: order?.down,
    move: order?.move ?? undefined,
    arcs: onarcs,
    archive: onarchive,
  });
  const items = $derived([
    { id: "edit", label: t("timeline.scene.edit") },
    ...(order
      ? [
          {
            id: "up",
            label: t("timeline.scene.up"),
            disabled: !order.up,
            separatorBefore: true,
          },
          {
            id: "down",
            label: t("timeline.scene.down"),
            disabled: !order.down,
          },
        ]
      : []),
    ...(order && order.move !== null
      ? [
          {
            id: "move",
            label: t("timeline.scene.move"),
            disabled: !order.move,
          },
        ]
      : []),
    ...(onarcs
      ? [
          {
            id: "arcs",
            label: t("timeline.scene.arcs"),
            separatorBefore: !order,
          },
        ]
      : []),
    {
      id: "archive",
      label: t("timeline.scene.archive"),
      danger: true,
      separatorBefore: true,
    },
  ]);

  function select(id: string): void {
    commands[id]?.();
  }

  // Chữ khớp nằm cuối chuỗi đang hiện: trước nó là số cảnh hay tên loại.
  const shifted = (range: Range | null | undefined, by: number) =>
    range ? ([range[0] + by, range[1] + by] as const) : null;
  const inName = $derived(
    shifted(hit?.title, name.length - scene.title.length),
  );
  const inDetail = $derived(
    shifted(hit?.summary, detail.length - (scene.summary ?? "").length),
  );

  // Nút ⋯ và menu của dòng giữ nghĩa riêng của chúng.
  const onRow = ({ target }: Event): boolean =>
    target instanceof Element &&
    target.closest("button:not([data-open])") === null;

  function pick(event: MouseEvent | KeyboardEvent): void {
    if (!onRow(event) || !onpick?.(event)) return;
    event.preventDefault();
    event.stopPropagation();
    (row?.querySelector<HTMLElement>("[data-open]") ?? row)?.focus({
      preventScroll: true,
    });
  }

  // Shift bấm không được bôi chữ của các dòng ở giữa.
  function hold(event: MouseEvent): void {
    if (onpick && onRow(event) && (event.shiftKey || event.ctrlKey))
      event.preventDefault();
  }
</script>

<!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
<li
  bind:this={row}
  class:marked={mark !== ""}
  class:planned
  class:selected
  class:current
  data-scene={scene.scene_id}
  data-selected={selected ? "" : undefined}
  data-found={hit ? (current ? "current" : "") : undefined}
  tabindex="-1"
  onmousedown={hold}
  onclickcapture={pick}
  onkeydowncapture={pick}
>
  <span class="dot" aria-hidden="true"></span>
  {#if onopen}
    <button type="button" class="name" data-open onclick={onopen}>
      {@render content()}
    </button>
  {:else}
    <span class="name">{@render content()}</span>
  {/if}
  {#if mark}
    <span class="mark" title={mark} data-arc-mark>{mark}</span>
  {/if}
  {#if planned}
    <span class="tag">{t("timeline.scene.planned")}</span>
  {:else if isWritten(scene) && scene.needs_reattach}
    <span class="tag">{t("timeline.scene.reattach")}</span>
  {/if}
  <MoreButton {label} {items} disabled={!writable} onselect={select} />
</li>
{#snippet content()}
  {#if selected}<span class="said">{t("timeline.select.chosen")}</span>{/if}
  <b><Highlight text={name} range={inName} {current} /></b>
  {#if detail}
    <small><Highlight text={detail} range={inDetail} {current} /></small>
  {/if}
{/snippet}
<!-- Không ghi được thì cả menu mờ như bản sao, nên chuột phải và Shift+F10 cũng không mở. -->
<ContextMenu
  target={writable ? row : undefined}
  {label}
  {items}
  onselect={select}
/>

<style>
  li {
    display: flex;
    align-items: center;
    gap: var(--space-3);
    padding: var(--space-2) var(--space-3);
    border: var(--border-width) solid var(--color-line);
    border-radius: var(--radius-control);
    background: var(--color-paper);
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
  }

  li.planned {
    border: var(--border-width) dashed var(--color-text-muted);
  }

  li:focus-visible {
    outline: var(--focus-ring-width) solid var(--color-focus);
  }

  li.marked {
    border-color: var(--color-accent);
    background: var(--color-selected);
  }

  /* Cảnh mà Enter vừa tới. */
  li.current {
    border-color: var(--color-accent);
  }

  /* Cảnh đang chọn để dời hay gắn Arc: viền liền, dày hơn cảnh thuộc Arc. */
  li.selected {
    border-color: var(--color-accent);
    border-style: solid;
    background: var(--color-selected);
    box-shadow: inset 0 0 0 var(--border-width) var(--color-accent);
  }

  /* `.dot` 10 px. */
  .dot {
    flex: none;
    inline-size: calc(var(--space-2) + var(--space-1) / 2);
    block-size: calc(var(--space-2) + var(--space-1) / 2);
    border-radius: var(--radius-pill);
    background: var(--color-accent);
  }

  .name {
    flex: 1;
    min-inline-size: 0;
  }

  button.name {
    padding: 0;
    border: 0;
    background: transparent;
    color: inherit;
    font: inherit;
    text-align: start;
    cursor: pointer;
  }

  button.name:hover b {
    text-decoration: underline;
  }

  button.name:focus-visible {
    outline: var(--focus-ring-width) solid var(--color-focus);
  }

  b,
  small {
    display: block;
    overflow-wrap: anywhere;
  }

  /* Chỉ cho trình đọc màn hình. */
  .said {
    position: absolute;
    inline-size: 1px;
    block-size: 1px;
    overflow: hidden;
    clip-path: inset(50%);
    white-space: nowrap;
  }

  b {
    font-weight: var(--font-weight-strong);
  }

  small,
  .tag,
  .mark {
    color: var(--color-text-muted);
    font-size: var(--font-size-label);
    line-height: var(--line-height-label);
  }

  /* Tên Arc dài không được ép tên cảnh: cắt một dòng, tên đủ ở chú giải, như dòng Chương (HD-395). */
  .mark {
    flex: none;
    max-inline-size: 50%;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    color: var(--color-accent);
  }

  .tag {
    flex: none;
  }

  /* Chế độ tương phản bỏ màu nền tự đặt (HD-522). */
  @media (forced-colors: active) {
    .dot {
      forced-color-adjust: none;
      background: CanvasText;
    }

    li.marked,
    li.current,
    li.selected {
      border-color: Highlight;
    }

    li.selected {
      outline: var(--border-width) solid Highlight;
    }
  }
</style>
