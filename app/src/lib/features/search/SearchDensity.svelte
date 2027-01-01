<!-- Dải mật độ: số đoạn khớp theo Chương (B5, phiếu P-E13, P-F32, P-F43). -->
<script lang="ts">
  import { t } from "../../i18n/translate";
  import { isComposing, stepIndex } from "../../ui/overlay/keyboard";
  import type { DocRow, densityVolumes } from "./results";

  interface Props {
    // Các Chương có khớp, theo thứ tự trên dải.
    chapters: readonly DocRow[];
    volumes: ReturnType<typeof densityVolumes>;
    // Chương đang xem; trống khi đang chọn hồ sơ hay Quyển.
    viewedKey: string | undefined;
    // Số Chương khớp và số Chương của phạm vi; trống khi chưa đếm hết.
    matched: { count: number; total: number } | undefined;
    // Đã đọc hết đoạn khớp; chưa hết thì không ghi số đoạn.
    complete: boolean;
    storyTitle: string | undefined;
    stale: boolean;
    onchapter: (key: string, focus?: boolean) => void;
  }
  let {
    chapters,
    volumes,
    viewedKey,
    matched,
    complete,
    storyTitle,
    stale,
    onchapter,
  }: Props = $props();

  let hoveredKey = $state<string>();

  const most = $derived(Math.max(1, ...chapters.map((row) => row.hits.length)));
  const current = $derived(chapters.findIndex(({ key }) => key === viewedKey));
  const viewed = $derived(chapters.find(({ key }) => key === viewedKey));
  const hovered = $derived(chapters.find(({ key }) => key === hoveredKey));
  const line = $derived(
    hovered
      ? barLabel(hovered.title, hovered.hits.length)
      : viewed
        ? t("search.results.density_current", { chapter: viewed.title })
        : t("search.results.density_hint"),
  );

  function barLabel(chapter: string, count: number) {
    return complete
      ? t("search.results.density_chapter", { chapter, count })
      : chapter;
  }

  function keydown(event: KeyboardEvent) {
    if (isComposing(event)) return;
    if (event.key === "Enter" || event.key === " ") {
      event.preventDefault();
      onchapter(chapters[Math.max(0, current)].key);
      return;
    }
    const key =
      event.key === "ArrowLeft"
        ? "ArrowUp"
        : event.key === "ArrowRight"
          ? "ArrowDown"
          : event.key;
    if (!["ArrowUp", "ArrowDown", "Home", "End"].includes(key)) return;
    event.preventDefault();
    const next = Math.max(0, stepIndex(chapters.length, current, key));
    if (next !== current) onchapter(chapters[next].key, false);
  }

  // Vạch chỉ rộng vài điểm ảnh, nên rê hay bấm đâu trên dải cũng tính cho Chương khớp gần nhất.
  function nearest(event: MouseEvent & { currentTarget: HTMLElement }) {
    let key: string | undefined;
    let shortest = Infinity;
    for (const bar of event.currentTarget.querySelectorAll<HTMLElement>(
      "[data-chapter]",
    )) {
      const { left, right } = bar.getBoundingClientRect();
      const distance = Math.abs((left + right) / 2 - event.clientX);
      if (distance < shortest) {
        shortest = distance;
        key = bar.dataset.chapter;
      }
    }
    return key;
  }
</script>

<div class="density" class:stale data-search-density>
  <p class="density-head">
    {#if storyTitle}<strong title={storyTitle}>
        {storyTitle}
      </strong>{/if}
    <span>
      {[
        t("search.results.density"),
        ...(matched
          ? [
              t("search.results.density_matched", {
                matched: matched.count,
                total: matched.total,
              }),
            ]
          : []),
        ...(complete
          ? [t("search.results.density_most", { count: most })]
          : []),
      ].join(" · ")}
    </span>
  </p>
  <div
    class="strip"
    data-density-strip
    role="slider"
    tabindex="0"
    aria-label={t("search.results.density")}
    aria-valuemin={1}
    aria-valuemax={chapters.length}
    aria-valuenow={Math.max(0, current) + 1}
    aria-valuetext={viewed
      ? barLabel(viewed.title, viewed.hits.length)
      : t("search.results.density_unviewed")}
    onkeydown={keydown}
    onclick={(event) => {
      const key = nearest(event);
      if (key) onchapter(key);
    }}
    onpointermove={(event) => (hoveredKey = nearest(event))}
    onpointerleave={() => (hoveredKey = undefined)}
  >
    {#each volumes as volume, group (group)}
      {@const title = volume.title || t("search.results.no_volume")}
      <div class="density-volume" style:flex-grow={volume.bars.length}>
        <div class="bars">
          {#each volume.bars as bar, offset (offset)}
            <span
              class="density-bar"
              class:unmatched={!bar.row}
              class:viewed-bar={bar.row && bar.row === viewed}
              style:--share={!bar.row
                ? 0
                : complete
                  ? bar.row.hits.length / most
                  : 1}
              data-chapter={bar.row?.key}
              title={barLabel(bar.title, bar.row?.hits.length ?? 0)}
            ></span>
          {/each}
        </div>
        <span class="volume-label" {title}>{title}</span>
      </div>
    {/each}
  </div>
  <!-- Dòng luôn có chỗ, để danh sách không nhảy khi chuyển sang hồ sơ hay Quyển. -->
  <p class="viewed" title={line}>{line}</p>
</div>

<style>
  .density {
    margin-block-end: var(--space-2);
    padding: var(--space-2);
    border: var(--border-width) solid var(--color-line);
    border-radius: var(--radius-control);
    background: var(--color-paper);
    color: var(--color-text-muted);
    font-size: var(--font-size-label);
  }
  .density-head,
  .viewed {
    margin: 0;
  }
  .density-head {
    display: flex;
    flex-wrap: wrap;
    gap: 0 var(--space-2);
  }
  .density-head strong {
    color: var(--color-text-soft);
    font-weight: var(--font-weight-strong);
  }
  .density-head strong,
  .volume-label,
  .viewed {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .viewed {
    min-block-size: var(--line-height-label);
    line-height: var(--line-height-label);
    color: var(--color-text-soft);
  }
  .strip {
    display: flex;
    gap: var(--space-1);
    cursor: pointer;
  }
  .strip:focus-visible {
    outline: var(--focus-ring-width) solid var(--color-focus);
    outline-offset: var(--focus-ring-width);
  }
  .stale {
    opacity: 0.55;
  }
  .density-volume {
    flex: 1 1 0;
    min-inline-size: 0;
  }
  .volume-label {
    display: block;
  }
  .bars {
    display: flex;
    align-items: stretch;
    block-size: calc(var(--control-height) - var(--space-1) / 2);
    margin-block-start: var(--space-1);
  }
  .density-bar {
    position: relative;
    flex: 1;
    min-inline-size: 0;
  }
  /* Khe nằm trong vạch, nên hàng trăm Chương vẫn vừa dải. */
  .density-bar::after {
    content: "";
    position: absolute;
    inset: auto min(var(--border-width), 25%) 0 0;
    block-size: max(var(--space-1), calc(var(--share) * 100%));
    border-radius: var(--space-1) var(--space-1) 0 0;
    background: var(--color-accent);
    opacity: 0.55;
  }
  .unmatched::after {
    block-size: calc(var(--space-1) / 2);
    border-radius: 0;
  }
  .density-bar:hover::after,
  .viewed-bar::after {
    opacity: 1;
  }
  .viewed-bar::after {
    background: var(--color-find-current);
  }
  @media (forced-colors: active) {
    .density-bar::after {
      forced-color-adjust: none;
      background: CanvasText;
      opacity: 1;
    }
    .viewed-bar::after {
      background: Highlight;
    }
  }
</style>
