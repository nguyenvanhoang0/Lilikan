<!--
  Trang so sánh hai phiên bản, và một phiên bản ở khung Phụ chỉ đọc (phiếu P-B82; A24 mục 2 `.cmp`, `.split`).
  Bên trái là bản số nhỏ. Mỗi chỗ khác là một đoạn; ← → đi qua từng chỗ.
-->
<script lang="ts">
  import { onMount, tick } from "svelte";
  import { t } from "../../i18n/translate";
  import { pageScroller } from "../../shell/scroll-pane";
  import type { ViewState } from "../../shell/view-state";
  import ViewStateNotice from "../../shell/ViewStateNotice.svelte";
  import type { DocVersionInfo } from "../../types/gen/DocVersionInfo";
  import type { JsonValue } from "../../types/gen/serde_json/JsonValue";
  import Button from "../../ui/basic/Button.svelte";
  import LoadingState from "../../ui/basic/LoadingState.svelte";
  import { isComposing } from "../../ui/overlay/keyboard";
  import type { Place, PlaceKind, TextRange } from "./compare";
  import { versionName, versionNumber } from "./labels";
  import VersionPane from "./VersionPane.svelte";

  export interface VersionText {
    readonly version: DocVersionInfo;
    readonly content: JsonValue;
    // Tên của mốc khi không phải bản mới nhất của phiên bản.
    readonly name?: string;
  }

  interface Props {
    situation: ViewState;
    before: VersionText | undefined;
    // Không có thì là một khung chỉ đọc.
    after?: VersionText;
    // Đang so hai bản, kể cả khi một bản không còn.
    comparing: boolean;
    places: readonly Place[];
    onclose: () => void;
    // Nằm trong một khung của Soạn thảo: cao theo khung, không theo cửa sổ. Một mốc thì đầu khung đã có tên và nút đóng.
    framed?: boolean;
  }

  let {
    situation,
    before,
    after,
    comparing,
    places,
    onclose,
    framed = false,
  }: Props = $props();

  let root = $state<HTMLElement>();
  let top = $state(0);
  let windowWidth = $state(0);
  // Chỗ đang xem gắn với đúng danh sách chỗ; so hai bản khác thì về chỗ đầu.
  let step = $state.raw<{ places: readonly Place[]; index: number }>();
  const index = $derived(step?.places === places ? step.index : 0);
  const place = $derived(places[index]);
  const complete = $derived(before && (after || !comparing));

  const marksOf = (side: "before" | "after") =>
    new Map<number, readonly PlaceKind[]>(
      places.flatMap((item) => {
        const position = item[side];
        return position === null ? [] : [[position, item.kinds] as const];
      }),
    );
  const wordsOf = (side: "before" | "after") =>
    new Map<number, readonly TextRange[]>(
      places.flatMap((item) => {
        const position = item[side];
        return position === null || !item.words
          ? []
          : [[position, item.words[side]] as const];
      }),
    );
  const beforeWords = $derived(wordsOf("before"));
  const afterWords = $derived(wordsOf("after"));
  const beforeMarks = $derived(marksOf("before"));
  const afterMarks = $derived(marksOf("after"));

  // Khung xem của vỏ chỉ có chiều cao tối thiểu; hai khung cần chiều cao cố định để tự cuộn.
  $effect(() => {
    void windowWidth;
    if (root)
      top = root.getBoundingClientRect().top + pageScroller(root).scrollTop;
  });

  // Vào trang là đi được ngay bằng ← →.
  onMount(() => root?.focus());

  function move(by: number): void {
    const next = index + by;
    if (next < 0 || next >= places.length) return;
    const page = root?.ownerDocument;
    const onButton = page?.activeElement?.closest("[data-step]") !== null;
    step = { places, index: next };
    // Tới đầu hoặc cuối thì nút vừa bấm mờ đi: đưa focus sang nút còn lại.
    if (onButton)
      void tick().then(() => {
        const focused = page?.activeElement;
        if (focused?.matches("[data-step] button:enabled")) return;
        root?.querySelector<HTMLElement>("[data-step] button:enabled")?.focus();
      });
  }

  function onkeydown(event: KeyboardEvent): void {
    if (
      (event.key !== "ArrowLeft" && event.key !== "ArrowRight") ||
      event.ctrlKey ||
      event.altKey ||
      event.metaKey ||
      event.shiftKey ||
      isComposing(event)
    )
      return;
    event.preventDefault();
    move(event.key === "ArrowLeft" ? -1 : 1);
  }
</script>

<svelte:window bind:innerWidth={windowWidth} />

{#snippet closeButton()}
  <span class="close">
    <Button
      label={t(comparing ? "versions.compare.close" : "versions.side.close")}
      onclick={onclose}
    />
  </span>
{/snippet}

<!-- svelte-ignore a11y_no_noninteractive_element_interactions (← → là phím tắt của cả trang, nút vẫn có riêng.) -->
<section
  class="compare"
  data-frame-focus={comparing || undefined}
  class:framed
  aria-label={t(
    comparing ? "versions.compare.title" : "versions.side.read_only",
  )}
  tabindex="-1"
  bind:this={root}
  style:--top={`${top}px`}
  {onkeydown}
>
  <ViewStateNotice state={situation} />
  {#if situation === "loading"}
    <LoadingState />
  {:else if !complete}
    <div class="bar">
      <p role="status">{t("versions.compare.missing")}</p>
      {#if comparing || !framed}{@render closeButton()}{/if}
    </div>
  {:else if before && !after}
    <div class="split">
      <VersionPane
        heading={framed
          ? versionName(before.version)
          : t("versions.side.label", { version: versionName(before.version) })}
        content={before.content}
        bare={framed}
      >
        {#snippet actions()}
          {@render closeButton()}
        {/snippet}
      </VersionPane>
    </div>
  {:else if before && after}
    <div class="bar" role="region" aria-label={t("versions.compare.label")}>
      <b>
        {t("versions.compare.pair", {
          before: before.name ?? versionNumber(before.version),
          after: after.name ?? versionNumber(after.version),
        })}
      </b>
      {#if places.length === 0}
        <p role="status">{t("versions.compare.same")}</p>
      {:else}
        <span data-step>
          <Button
            label={t("versions.compare.previous")}
            disabled={index === 0}
            onclick={() => move(-1)}
          />
        </span>
        <output>
          {t("versions.compare.position", {
            current: index + 1,
            total: places.length,
          })}
        </output>
        <span data-step>
          <Button
            label={t("versions.compare.next")}
            disabled={index === places.length - 1}
            onclick={() => move(1)}
          />
        </span>
      {/if}
      <span class="spring"></span>
      {@render closeButton()}
    </div>
    <div class="split two">
      <VersionPane
        heading={before.name ?? versionName(before.version)}
        content={before.content}
        marks={beforeMarks}
        words={beforeWords}
        {place}
        side="before"
        compared
      />
      <VersionPane
        heading={after.name ?? versionName(after.version)}
        content={after.content}
        marks={afterMarks}
        words={afterWords}
        {place}
        side="after"
        compared
      />
    </div>
  {/if}
</section>

<style>
  .compare {
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
    box-sizing: border-box;
    block-size: calc(100vh - var(--top));
    padding: var(--space-4) var(--space-6);
    background: var(--color-bg);
  }

  .compare.framed {
    block-size: 100%;
    padding: 0;
  }

  /* Focus vào trang chỉ để nhận phím, không phải một nút. */
  .compare:focus {
    outline: none;
  }

  /* A24 `.cmp`. */
  .bar {
    display: flex;
    flex: none;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-2);
    padding: var(--space-2) var(--space-3);
    border: var(--border-width) solid var(--color-accent);
    border-radius: var(--radius-control);
    background: var(--color-paper);
  }

  .bar b {
    font-weight: var(--font-weight-strong);
  }

  .bar p {
    margin: 0;
  }

  /* A24 `.btn.ghost`: nút đóng là nút chìm, `Button` dùng chung chưa có biến thể này. */
  .close :global(button) {
    border-color: transparent;
  }

  .close :global(button:not(:hover)) {
    background: transparent;
  }

  .close :global(button:hover) {
    background: var(--color-selected);
  }

  output {
    min-inline-size: var(--space-7);
    text-align: center;
  }

  .spring {
    flex: 1;
  }

  .split {
    display: grid;
    flex: 1;
    grid-template-columns: minmax(0, 1fr);
    grid-template-rows: minmax(0, 1fr);
    gap: var(--space-4);
    min-block-size: 0;
  }

  .two {
    grid-template-columns: repeat(2, minmax(0, 1fr));
  }
</style>
