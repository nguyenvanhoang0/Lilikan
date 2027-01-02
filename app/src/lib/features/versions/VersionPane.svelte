<!-- Một khung đọc của trang so sánh (phiếu P-B82; A24 `.paper.ro`): tên bản, rồi bản văn chỉ đọc tự cuộn. -->
<script lang="ts">
  import type { Snippet } from "svelte";
  import { t } from "../../i18n/translate";
  import type { JsonValue } from "../../types/gen/serde_json/JsonValue";
  import {
    blocksOf,
    runsOf,
    splitRuns,
    typeOf,
    type Place,
    type PlaceKind,
    type TextRange,
  } from "./compare";

  interface Props {
    heading: string;
    content: JsonValue;
    // Kiểu khác của từng đoạn, theo vị trí.
    marks?: ReadonlyMap<number, readonly PlaceKind[]>;
    // Chữ khác với bản kia trong từng đoạn «Sửa», theo vị trí.
    words?: ReadonlyMap<number, readonly TextRange[]>;
    // Chỗ đang xem, và khung này là bản nào của chỗ đó.
    place?: Place;
    side?: "before" | "after";
    actions?: Snippet;
    // Đứng cạnh bản kia: lề hẹp để chữ còn đủ rộng.
    compared?: boolean;
    // Nơi dùng đã có đầu riêng: `heading` chỉ còn là tên vùng.
    bare?: boolean;
  }

  let {
    heading,
    content,
    marks = new Map(),
    words = new Map(),
    place,
    side = "before",
    actions,
    compared = false,
    bare = false,
  }: Props = $props();

  // Dấu đi kèm chữ, để nhận ra kiểu khác mà không cần nhìn màu.
  const SIGNS: Readonly<Record<PlaceKind, string>> = {
    added: "+",
    removed: "−",
    moved: "↕",
    changed: "✎",
    format: "¶",
  };
  const blocks = $derived(blocksOf(content));
  const current = $derived(place?.[side] ?? null);
  let area = $state<HTMLElement>();

  // Theo `place` chứ không theo vị trí: hai chỗ liền nhau trỏ về cùng một đoạn thì mỗi chỗ vẫn cuộn lại.
  $effect(() => {
    if (!place || !area) return;
    const scrollTo = side === "before" ? place.scrollBefore : place.scrollAfter;
    if (scrollTo === null) return;
    const block = area.querySelector(`[data-position="${scrollTo}"]`);
    if (!block) return;
    // Đặt đoạn cách mép trên một phần tư khung, để còn thấy đoạn đứng trước.
    area.scrollTop +=
      block.getBoundingClientRect().top -
      area.getBoundingClientRect().top -
      area.clientHeight / 4;
  });
</script>

<section class="pane" class:bare aria-label={heading}>
  {#if !bare}
    <header>
      <h2>{heading}</h2>
      <span class="scope">{t("versions.side.read_only")}</span>
      {@render actions?.()}
    </header>
  {/if}
  <!-- svelte-ignore a11y_no_noninteractive_tabindex (Vùng cuộn phải tới được bằng bàn phím.) -->
  <div
    class="text"
    class:beside={compared}
    role="group"
    tabindex="0"
    aria-label={heading}
    lang="vi"
    bind:this={area}
    data-pane-text
  >
    {#each blocks as { node, position }, index (index)}
      {#if position === null}
        <hr />
      {:else}
        {@const kinds = marks.get(position) ?? []}
        <div
          class={["block", kinds[0], typeOf(node)]}
          class:here={position === current}
          aria-current={position === current || undefined}
          data-position={position}
        >
          {#if kinds.length > 0}
            <span class="kinds">
              {#each kinds as kind (kind)}
                <span class="kind">
                  <span aria-hidden="true">{SIGNS[kind]}</span>
                  {t(`versions.compare.${kind}`)}
                </span>
              {/each}
            </span>
          {/if}
          <p>
            {#each splitRuns(runsOf(node), words.get(position) ?? []) as { text, differs, bold, italic, underline, strike, link }, run (run)}<svelte:element
                this={differs ? (side === "before" ? "del" : "ins") : "span"}
                class:bold
                class:italic
                class:underline={underline || link}
                class:strike
                class:link
              >
                {#if differs}<span class="spoken">
                    {t(`versions.compare.word_${side}`)}
                  </span>{/if}{text}
              </svelte:element>{/each}
          </p>
        </div>
      {/if}
    {/each}
  </div>
</section>

<style>
  .pane {
    display: flex;
    flex-direction: column;
    min-inline-size: 0;
    min-block-size: 0;
    border: var(--border-width) solid var(--color-line);
    border-radius: var(--radius-control);
    background: var(--color-paper);
    overflow: hidden;
  }

  /* Khung của Soạn thảo đã có viền và lề: thêm một lớp nữa chỉ bớt chỗ của chữ. */
  .pane.bare {
    border: 0;
    border-radius: 0;
  }

  .bare .text {
    padding-inline: 0;
  }

  .bare .block {
    padding-inline: var(--space-2);
  }

  header {
    display: flex;
    flex: none;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-2);
    padding: var(--space-2) var(--space-4);
    border-block-end: var(--border-width) solid var(--color-line);
  }

  h2 {
    flex: 1;
    min-inline-size: 0;
    margin: 0;
    overflow-wrap: anywhere;
    font-size: var(--font-size-body);
    font-weight: var(--font-weight-strong);
    line-height: var(--line-height-body);
  }

  .scope {
    padding: 0 var(--space-2);
    border-radius: var(--radius-pill);
    background: var(--color-selected);
    font-size: var(--font-size-label);
    line-height: var(--line-height-secondary);
  }

  .text {
    position: relative;
    flex: 1;
    min-block-size: 0;
    overflow: auto;
    padding: var(--space-5);
    /* A24 `.paper.ro` dùng `--bg2` để tách khỏi trang viết; chưa có token riêng nên lấy nền trang. */
    background: var(--color-bg);
    font-family: var(--editor-font);
    font-size: var(--editor-font-size);
    line-height: var(--editor-line-height);
  }

  .text.beside {
    padding-inline: var(--space-2);
  }

  .text:focus-visible {
    outline: var(--focus-ring-width) solid var(--color-focus);
    outline-offset: calc(-1 * var(--focus-ring-width));
  }

  .block {
    margin-block-end: var(--space-3);
    padding: var(--space-1) var(--space-3);
    border-inline-start: var(--focus-ring-width) solid transparent;
    border-radius: var(--radius-paper);
  }

  .beside .block {
    padding-inline: var(--space-2);
  }

  /* Đọc một mình thì dàn đoạn như vùng viết đứng cạnh (`DocEditor`); so sánh cần chỗ cho nhãn kiểu khác. */
  .text:not(.beside) .block {
    margin-block-end: var(--space-2);
    padding-block: 0;
  }

  .text:not(.beside) .paragraph > p {
    text-indent: var(--writing-indent);
  }

  .heading {
    font-weight: var(--font-weight-strong);
  }

  .added,
  .changed,
  .format,
  .moved {
    border-color: var(--color-accent);
    background: color-mix(in srgb, var(--color-accent) 12%, transparent);
  }

  .removed {
    border-color: var(--color-error);
    background: var(--color-error-bg);
  }

  .here {
    outline: var(--focus-ring-width) solid var(--color-accent);
  }

  .kinds {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-3);
    color: var(--color-text);
    font-family: var(--font-ui);
    font-size: var(--font-size-label);
    font-weight: var(--font-weight-strong);
    line-height: var(--line-height-label);
  }

  p {
    margin: 0;
    overflow-wrap: anywhere;
    white-space: pre-wrap;
  }

  /* «Sửa» chỉ tô đoạn; đây là đúng chữ khác. Gạch chân bằng bóng để không lẫn với chữ gạch chân của tác giả. */
  del,
  ins {
    border-radius: var(--radius-paper);
    background: color-mix(in srgb, var(--color-accent) 32%, transparent);
    box-shadow: inset 0 calc(-1 * var(--focus-ring-width)) var(--color-accent);
    text-decoration: none;
    box-decoration-break: clone;
  }

  del {
    background: color-mix(in srgb, var(--color-error) 24%, transparent);
    box-shadow: inset 0 calc(-1 * var(--focus-ring-width)) var(--color-error);
  }

  /* Tương phản cao bỏ bóng và thay màu nền (HD-535). */
  @media (forced-colors: active) {
    del,
    ins {
      outline: var(--border-width) solid Highlight;
    }

    del {
      outline-style: dashed;
    }
  }

  /* Chỉ cho trình đọc màn hình; không theo chữ khi sao chép. */
  .spoken {
    position: absolute;
    inline-size: 1px;
    block-size: 1px;
    overflow: hidden;
    clip-path: inset(50%);
    white-space: nowrap;
    user-select: none;
  }

  .bold {
    font-weight: var(--font-weight-strong);
  }

  .italic {
    font-style: italic;
  }

  .underline {
    text-decoration-line: underline;
  }

  .strike {
    text-decoration-line: line-through;
  }

  .underline.strike {
    text-decoration-line: underline line-through;
  }

  .link {
    color: var(--color-accent);
  }

  hr {
    inline-size: var(--space-8);
    margin: var(--space-5) auto;
    border: 0;
    border-block-start: var(--border-width) solid var(--color-line);
  }
</style>
