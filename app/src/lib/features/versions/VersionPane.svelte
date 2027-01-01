<!-- Một khung đọc của trang so sánh (phiếu P-B82; A24 `.paper.ro`): tên bản, rồi bản văn chỉ đọc tự cuộn. -->
<script lang="ts">
  import type { Snippet } from "svelte";
  import { t } from "../../i18n/translate";
  import type { JsonValue } from "../../types/gen/serde_json/JsonValue";
  import {
    blocksOf,
    runsOf,
    typeOf,
    type Place,
    type PlaceKind,
  } from "./compare";

  interface Props {
    heading: string;
    content: JsonValue;
    // Kiểu khác của từng đoạn, theo vị trí.
    marks?: ReadonlyMap<number, readonly PlaceKind[]>;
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

<section class="pane" aria-label={heading}>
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
          class={["block", kinds[0] ?? "same", typeOf(node)]}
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
            {#each runsOf(node) as { text, bold, italic, underline, strike, link }, run (run)}<span
                class:bold
                class:italic
                class:underline={underline || link}
                class:strike
                class:link
              >
                {text}
              </span>{/each}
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

  /* Tương phản cao tô viền trong suốt thành vạch: đoạn không đổi bỏ viền và bù lề (HD-415). */
  @media (forced-colors: active) {
    .block.same {
      border-inline-start: 0;
      margin-inline-start: var(--focus-ring-width);
    }
  }
</style>
