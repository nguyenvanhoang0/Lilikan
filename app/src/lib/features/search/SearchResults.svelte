<script lang="ts">
  import { tick } from "svelte";
  import { SvelteMap } from "svelte/reactivity";
  import { t } from "../../i18n/translate";
  import { placeText } from "../../text/match-place";
  import Highlight from "../../ui/basic/Highlight.svelte";
  import {
    formatCount,
    matchesName,
    nameRange,
    segmentNumber,
    type DocRow,
    type ResultRow,
    type VolumeRow,
  } from "./results";

  interface Props {
    // Dòng khớp tên Chương: khối riêng trên đầu, ở trang nào cũng vậy (phiếu P-F43).
    titles: DocRow[];
    wiki: ResultRow[];
    // Gồm cả hồ sơ khớp mà danh sách không hiện hết.
    wikiTotal: number;
    drafts: ResultRow[];
    selected: ResultRow | undefined;
    segment: number;
    groupByVolume: boolean;
    chapterCounts: boolean;
    // Tổng số đoạn khớp của Bản thảo; không có khi chưa tìm Bản thảo.
    segments: number | undefined;
    // `segments` chỉ là mức trần, còn đoạn khớp chưa đếm.
    segmentsCapped?: boolean;
    // Đã đọc hết đoạn khớp; chưa hết thì mọi số đếm từ phần đã đọc đều thiếu nên không ghi.
    complete: boolean;
    // Tổng của từng Quyển trên mọi trang; rỗng khi kết quả đọc về chưa đủ để đếm đúng.
    volumeTotals: readonly VolumeRow[];
    onselect: (row: ResultRow, segment?: number) => void;
    onchapter: (key: string) => void;
    typeTitle: (code: string) => string;
  }

  let {
    titles,
    wiki,
    wikiTotal,
    drafts,
    selected,
    segment,
    groupByVolume,
    chapterCounts,
    segments,
    segmentsCapped = false,
    complete,
    volumeTotals,
    onselect,
    onchapter,
    typeTitle,
  }: Props = $props();
  const uid = $props.id();
  const FIRST_EXCERPTS = 5;
  const MORE_EXCERPTS = 10;
  let shown = $state(FIRST_EXCERPTS);
  let closed = $state<string[]>([]);
  let selectedButtonKey = "";
  const volumes = $derived.by(() => {
    const groups = new SvelteMap<
      string,
      { title: string; rows: ResultRow[]; total: VolumeRow | undefined }
    >();
    for (const row of drafts) {
      const hit = "hits" in row ? row.hits[0] : undefined;
      const id =
        hit?.volumeId ?? (hit?.kind === "draft" ? "draft" : "unassigned");
      const title =
        hit?.hit.volume_title ??
        (hit?.kind === "draft"
          ? t("search.doc_kind.draft")
          : t("search.results.no_volume"));
      const group = groups.get(id) ?? {
        title,
        rows: [],
        total: volumeTotals.find(({ key }) => key === id),
      };
      group.rows.push(row);
      groups.set(id, group);
    }
    return [...groups.entries()];
  });

  $effect(() => {
    if (selected?.key !== selectedButtonKey) {
      selectedButtonKey = selected?.key ?? "";
      shown = FIRST_EXCERPTS;
    }
  });

  export function revealChapter(key: string) {
    const volume = groupByVolume
      ? volumes.find(([, group]) =>
          group.rows.some((row) => row.key === key),
        )?.[0]
      : undefined;
    closed = closed.filter((group) => group !== "drafts" && group !== volume);
  }

  // Khóa các dòng đang hiện theo thứ tự trên màn, trừ nhóm đang thu gọn.
  export function visibleKeys(): string[] {
    const shownDrafts = closed.includes("drafts")
      ? []
      : groupByVolume
        ? volumes.flatMap(([key, group]) =>
            closed.includes(key) ? [] : group.rows,
          )
        : drafts;
    return [
      ...titles,
      ...(closed.includes("wiki") ? [] : wiki),
      ...shownDrafts,
    ].map(({ key }) => key);
  }

  // Hết phần còn lại thì nút «Hiện thêm» biến mất: focus tới dòng mới hiện đầu tiên.
  function showMore(event: MouseEvent, from: number) {
    const group = (event.currentTarget as HTMLElement).closest(".occurrences");
    shown = from + MORE_EXCERPTS;
    void tick().then(() => {
      const { document } = globalThis;
      if (document.activeElement === document.body)
        group?.querySelectorAll<HTMLElement>(".occurrence")[from]?.focus();
    });
  }

  function segmentTitle(hit: DocRow["hits"][number]) {
    return t("search.results.segment", {
      number: segmentNumber(hit.hit.segment_key) ?? "",
    });
  }

  function toggle(key: string) {
    closed = closed.includes(key)
      ? closed.filter((item) => item !== key)
      : [...closed, key];
  }
</script>

{#snippet result(row: ResultRow)}
  {@const active = selected?.key === row.key}
  <button
    type="button"
    class="row"
    aria-pressed={active}
    data-search-result={row.key}
    onclick={() => onselect(row)}
  >
    <span class="title">
      <strong>
        {#if row.kind === "wiki"}
          <Highlight text={row.title} range={nameRange(row)} />
        {:else if row.kind === "volume"}
          {row.title || t("search.results.no_volume")}
        {:else}
          {row.title}
        {/if}
      </strong>
      {#if row.kind === "wiki"}
        <span class="chip">
          {t(
            row.match.place.kind === "title"
              ? "search.results.match_primary"
              : matchesName(row)
                ? "search.results.match_alias"
                : "search.results.match_content",
          )}
        </span>
        {#if row.match.hidden}
          <span class="chip">{t("wiki_browse.match.hidden")}</span>
        {/if}
      {:else if row.kind === "chapter" && complete}
        <span class="count">
          {t("search.results.segments", { count: row.hits.length })}
        </span>
      {:else if row.kind === "segment"}
        <span class="count">{segmentTitle(row.hits[0])}</span>
      {:else if row.kind === "title"}
        <span class="chip">
          {t(`search.results.title_match_${row.hits[0].kind}`)}
        </span>
      {/if}
    </span>
    {#if row.kind === "wiki"}
      <span class="path">
        {t("search.results.wiki_path", {
          type: row.match.types.map(typeTitle).join(", "),
        })}
      </span>
      <span class="excerpt">
        {#if matchesName(row)}{row.match.summary ?? ""}{:else}
          {placeText(row.match.place)}:
          <Highlight text={row.match.excerpt} range={row.match.match_utf16} />
        {/if}
      </span>
    {:else if row.kind === "volume"}
      {#if complete}<span class="path">
          {t(
            chapterCounts
              ? "search.results.volume_count"
              : "search.results.volume_draft_count",
            {
              segments: row.count,
              matched: row.chapters.filter(
                (chapter) => chapter.hits[0].kind === "chapter",
              ).length,
              total: row.chaptersInScope,
            },
          )}
        </span>{/if}
    {:else}
      {@const { hit, kind } = row.hits[0]}
      <!-- Đã đứng dưới tiêu đề Quyển thì không lặp tên Quyển. -->
      {#if row.kind === "title" || !groupByVolume || hit.volume_title === null}<span
          class="path"
        >
          {hit.volume_title ?? t(`search.doc_kind.${kind}`)}
        </span>{/if}
      {#if row.kind !== "title"}<span class="excerpt">
          <Highlight
            text={hit.excerpt}
            range={hit.match_utf16}
            current={active && row.kind === "segment"}
          />
        </span>{/if}
    {/if}
  </button>
  {#if active && row.kind === "chapter"}
    <div
      class="occurrences"
      role="group"
      data-search-excerpts
      aria-label={t("search.results.excerpts")}
    >
      {#each row.hits.slice(0, Math.max(shown, segment + 1)) as hit, index (hit.hit.segment_key)}
        <button
          type="button"
          class="occurrence"
          aria-current={index === segment ? "true" : undefined}
          data-search-segment
          onclick={() => onselect(row, index)}
        >
          <small>{segmentTitle(hit)}</small>
          <span>
            <Highlight
              text={hit.hit.excerpt}
              range={hit.hit.match_utf16}
              current={index === segment}
            />
          </span>
        </button>
      {/each}
      {#if row.hits.length > Math.max(shown, segment + 1)}
        <button
          class="link"
          type="button"
          onclick={(event) => showMore(event, Math.max(shown, segment + 1))}
        >
          {t(complete ? "search.results.more" : "search.results.more_partial", {
            next: Math.min(
              MORE_EXCERPTS,
              row.hits.length - Math.max(shown, segment + 1),
            ),
            remaining: row.hits.length - Math.max(shown, segment + 1),
          })}
        </button>
      {/if}
    </div>
  {:else if active && row.kind === "volume"}
    <div
      class="occurrences"
      role="group"
      data-search-excerpts
      aria-label={t(
        chapterCounts ? "search.results.chapters" : "search.results.drafts",
      )}
    >
      {#each row.chapters.slice(0, shown) as chapter (chapter.key)}
        <button
          type="button"
          class="occurrence"
          onclick={() => onchapter(chapter.key)}
        >
          <span>{chapter.title}</span>{#if complete}<small>
              {t("search.results.segments", { count: chapter.hits.length })}
            </small>{/if}
        </button>
      {/each}
      {#if row.chapters.length > shown}
        <button
          type="button"
          class="link"
          onclick={(event) => showMore(event, shown)}
        >
          {t(
            `search.results.more_${chapterCounts ? "chapters" : "drafts"}${complete ? "" : "_partial"}`,
            {
              next: Math.min(MORE_EXCERPTS, row.chapters.length - shown),
              remaining: row.chapters.length - shown,
            },
          )}
        </button>
      {/if}
    </div>
  {/if}
{/snippet}

{#if titles.length}
  <section class="group" aria-label={t("search.results.titles")}>
    {#each titles as row (row.key)}{@render result(row)}{/each}
  </section>
{/if}
{#if wiki.length}
  <section class="group">
    <button
      type="button"
      class="group-title"
      aria-expanded={!closed.includes("wiki")}
      aria-describedby={`${uid}-wiki`}
      onclick={() => toggle("wiki")}
    >
      <span aria-hidden="true">{closed.includes("wiki") ? "▸" : "▾"}</span>{t(
        "search.source.wiki",
      )}
      <small id={`${uid}-wiki`} aria-hidden="true">
        {wikiTotal > wiki.length
          ? t("search.results.wiki_note_partial", {
              shown: wiki.length,
              total: wikiTotal,
            })
          : t("search.results.wiki_note", { count: wiki.length })}
      </small>
    </button>
    {#if !closed.includes("wiki")}
      {#each wiki as row (row.key)}{@render result(row)}{/each}
    {/if}
  </section>
{/if}
{#if drafts.length}
  <section class="group">
    <button
      type="button"
      class="group-title"
      aria-expanded={!closed.includes("drafts")}
      aria-describedby={segments === undefined ? undefined : `${uid}-drafts`}
      onclick={() => toggle("drafts")}
    >
      <span aria-hidden="true">{closed.includes("drafts") ? "▸" : "▾"}</span>{t(
        "search.source.drafts",
      )}
      {#if segments !== undefined}
        <small id={`${uid}-drafts`} aria-hidden="true">
          {segmentsCapped
            ? t("search.results.segments_capped", {
                count: formatCount(segments),
              })
            : t("search.results.segments", { count: segments })}
        </small>
      {/if}
    </button>
    {#if !closed.includes("drafts")}
      {#if groupByVolume}
        {#each volumes as [key, group], index (key)}
          <button
            type="button"
            class="volume"
            aria-expanded={!closed.includes(key)}
            aria-describedby={group.total
              ? `${uid}-volume-${index}`
              : undefined}
            onclick={() => toggle(key)}
          >
            <span aria-hidden="true">
              {closed.includes(key) ? "▸" : "▾"}
            </span>{group.title}
            {#if group.total}
              <small id={`${uid}-volume-${index}`} aria-hidden="true">
                {t("search.results.volume_note", {
                  items: group.total.chapters.length,
                  segments: group.total.count,
                })}
              </small>
            {/if}
          </button>
          {#if !closed.includes(key)}
            {#each group.rows as row (row.key)}{@render result(row)}{/each}
          {/if}
        {/each}
      {:else}
        {#each drafts as row (row.key)}{@render result(row)}{/each}
      {/if}
    {/if}
  </section>
{/if}

<style>
  .group {
    margin-block-end: var(--space-2);
  }
  button {
    border: 0;
    background: transparent;
    color: var(--color-text);
    font: inherit;
    text-align: start;
    cursor: pointer;
  }
  /* Vòng nằm trong nút vì danh sách cuộn cắt phần ngoài. */
  button:focus-visible {
    outline: var(--focus-ring-width) solid var(--color-focus);
    outline-offset: calc(-1 * var(--focus-ring-width));
  }
  .group-title,
  .volume,
  .occurrence {
    display: flex;
    align-items: baseline;
    gap: var(--space-2);
    inline-size: 100%;
  }
  .group-title {
    padding: var(--space-1) 0;
    color: var(--color-text-muted);
    font-size: var(--font-size-label);
    font-weight: var(--font-weight-strong);
    letter-spacing: var(--label-tracking);
    text-transform: uppercase;
  }
  .group-title small,
  .volume small {
    color: var(--color-text-muted);
    font-size: var(--font-size-label);
    font-weight: var(--font-weight-regular);
    letter-spacing: 0;
    text-transform: none;
  }
  .volume small {
    flex: none;
  }
  .volume {
    padding: var(--space-1);
    overflow-wrap: anywhere;
    border-block-end: var(--border-width) solid var(--color-line);
    font-weight: var(--font-weight-strong);
  }
  .row {
    display: grid;
    inline-size: 100%;
    min-inline-size: 0;
    gap: var(--space-1);
    margin-block-end: var(--space-1);
    padding: var(--space-2);
    border: var(--border-width) solid transparent;
    border-radius: var(--radius-control);
    overflow-wrap: anywhere;
  }
  .row:hover,
  .occurrence:hover {
    background: color-mix(in srgb, var(--color-text) 9%, transparent);
  }
  .row[aria-pressed="true"] {
    border-color: var(--color-accent);
    background: var(--color-selected);
  }
  .title {
    display: flex;
    align-items: baseline;
    flex-wrap: wrap;
    gap: var(--space-1) var(--space-2);
  }
  .title strong {
    min-inline-size: 0;
  }
  .title .count {
    margin-inline-start: auto;
  }
  .count,
  .chip {
    padding-inline: var(--space-2);
    border-radius: var(--radius-pill);
    background: var(--color-paper);
    color: var(--color-text);
    font-size: var(--font-size-label);
  }
  .chip {
    background: var(--color-chip);
    color: var(--color-accent);
    font-weight: var(--font-weight-strong);
  }
  .path,
  .excerpt,
  .occurrence {
    color: var(--color-text-muted);
    font-size: var(--font-size-secondary);
  }
  .excerpt,
  .occurrence {
    color: var(--color-text-soft);
  }
  .occurrences {
    margin: 0 0 var(--space-2) var(--space-3);
    padding-inline-start: var(--space-2);
    border-inline-start: var(--focus-ring-width) solid var(--color-accent);
  }
  .occurrence {
    padding: var(--space-1) var(--space-2);
    border-radius: var(--radius-control);
    overflow-wrap: anywhere;
  }
  .occurrence small {
    flex: none;
  }
  .occurrence[aria-current="true"] {
    background: var(--color-selected);
    color: var(--color-text);
  }
  .link {
    padding: var(--space-1) var(--space-2);
    color: var(--color-accent);
    font-size: var(--font-size-secondary);
    text-decoration: underline;
  }

  @media (forced-colors: active) {
    .row {
      border-color: Canvas;
    }

    .row[aria-pressed="true"] {
      outline: var(--focus-ring-width) solid Highlight;
      outline-offset: calc(-1 * var(--focus-ring-width));
    }
  }
</style>
