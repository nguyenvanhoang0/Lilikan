<script lang="ts">
  import { appCommands } from "../../bridge/app-commands";
  import type {
    DocResult,
    SearchCommands,
    SearchOpenTarget,
    TargetVersion,
  } from "../../bridge/search";
  import { isAppError } from "../../bridge/gen/commands";
  import { t } from "../../i18n/translate";
  import Button from "../../ui/basic/Button.svelte";
  import Highlight from "./Highlight.svelte";
  import type { VerRevisionGetReq } from "../../types/gen/VerRevisionGetReq";
  import { previewPassages, readPassages, type Passage } from "./passages";
  import {
    docTitle,
    isNameMatch,
    nameRanges,
    segmentNumber,
    type ResultRow,
    type WikiRow,
  } from "./results";
  import { placeLabel } from "./place-label";

  interface Props {
    commands: SearchCommands;
    row: ResultRow | undefined;
    segment: number;
    chapterCounts: boolean;
    // Đã đọc hết đoạn khớp; chưa hết thì số liệu Quyển sẽ thiếu nên không ghi.
    complete: boolean;
    // Tên Truyện của phạm vi đang tìm; trống khi phạm vi không thuộc Truyện nào.
    storyTitle: string | undefined;
    // Đoạn đang xem là đoạn thứ mấy trong các đoạn khớp của Chương.
    position: number;
    length: number;
    // Đang ở dòng đầu, dòng cuối của danh sách.
    first: boolean;
    last: boolean;
    // Đang tìm câu mới: kết quả còn hiện là của câu cũ nên chưa cho mở; `stale` là lúc đã chờ đủ lâu để làm mờ.
    locked: boolean;
    stale: boolean;
    onstay: () => void;
    onsegment: (delta: number) => void;
    onresult: (delta: number) => void;
    onmentions: (row: WikiRow) => void;
    onchapter: (key: string) => void;
    typeTitle: (code: string) => string;
    onopen: (target: SearchOpenTarget) => void;
  }
  let {
    commands,
    row,
    segment,
    chapterCounts,
    complete,
    storyTitle,
    position,
    length,
    first,
    last,
    locked,
    stale,
    onstay,
    onsegment,
    onresult,
    onmentions,
    onchapter,
    typeTitle,
    onopen,
  }: Props = $props();

  type OpenNotice = {
    title: string;
    description: string;
    tip: boolean;
    error: boolean;
    revision?: string;
    position?: { segment_key: string; offset_utf16: number };
  };

  const current = $derived(
    row && "hits" in row ? row.hits[segment] : undefined,
  );
  // Mốc của kết quả, đọc khi chọn; đi giữa các đoạn của cùng mốc thì không đọc lại.
  const revisionKey = $derived(
    current && current.hit.segment_key
      ? JSON.stringify({
          revision_id: current.hit.revision_id,
          context_id: current.hit.context_id,
          doc_id: current.hit.source_id,
        } satisfies VerRevisionGetReq)
      : "",
  );
  let passages = $state.raw<readonly Passage[]>([]);
  $effect(() => {
    const key = revisionKey;
    passages = [];
    if (!key) return;
    let open = true;
    void commands
      .verRevisionGet(JSON.parse(key) as VerRevisionGetReq)
      .then(({ content }) => {
        if (open) passages = readPassages(content);
      })
      // Mốc đã dọn hay Chương đã dời: chỉ ẩn đoạn kề, đoạn trích vẫn còn.
      .catch(() => undefined);
    return () => {
      open = false;
    };
  });
  const shownPassages = $derived(
    row && "hits" in row ? previewPassages(row.hits, segment, passages) : [],
  );

  // «Truyện › Quyển · Đoạn k»: phần nào thiếu thì bỏ cùng dấu ngăn của nó.
  const path = $derived.by(() => {
    if (!current) return "";
    const place = [
      storyTitle,
      current.hit.volume_title ??
        (current.kind === "draft" ? t("search.doc_kind.draft") : undefined),
    ].filter(Boolean);
    const number = segmentNumber(current.hit.segment_key);
    return [
      place.join(" › "),
      number === null ? "" : t("search.results.segment", { number }),
    ]
      .filter(Boolean)
      .join(" · ");
  });
  const volumeFacts = $derived.by(() => {
    if (row?.kind !== "volume" || !complete) return [];
    const drafts = row.chapters.filter(({ hits }) => hits[0].kind === "draft");
    const most = row.chapters.reduce((top, chapter) =>
      chapter.hits.length > top.hits.length ? chapter : top,
    );
    return [
      // Nhóm chỉ có nháp thì không có Chương nào để đếm.
      ...(chapterCounts && row.chaptersInScope
        ? [
            {
              label: t("search.preview.volume_matched"),
              value: t("search.preview.volume_ratio", {
                matched: row.chapters.length - drafts.length,
                total: row.chaptersInScope,
              }),
            },
          ]
        : []),
      { label: t("search.preview.volume_segments"), value: String(row.count) },
      {
        label: t("search.preview.volume_most"),
        value: t("search.results.density_chapter", {
          chapter: most.title,
          count: most.hits.length,
        }),
      },
      ...(drafts.length
        ? [
            {
              label: t("search.preview.volume_drafts"),
              value: String(drafts.length),
            },
          ]
        : []),
    ];
  });
  const firstChapter = $derived(
    row?.kind === "volume"
      ? row.chapters.find(({ hits }) => hits[0].kind === "chapter")
      : undefined,
  );
  let busy = $state(false);
  let notice = $state<OpenNotice | null>(null);
  let active = 0;
  const app = appCommands();
  let profileOpen = $state(false);
  function openProfile({ profile }: WikiRow) {
    if (commands.opensProfiles)
      app.navigate({
        page: "feature",
        id: "wiki-profile",
        params: new URLSearchParams({ id: profile.id }),
      });
    else profileOpen = true;
  }

  $effect(() => {
    // Đích đến muộn của lựa chọn cũ không được đổi khung xem đang mở.
    void row;
    void segment;
    void locked;
    active += 1;
    busy = false;
    notice = null;
    profileOpen = false;
    return () => {
      active += 1;
    };
  });

  function explanation(kind: string, tip = false, error = false): OpenNotice {
    return {
      title: t(`search.target.${kind}`),
      description: t(`search.target.${kind}_detail`),
      tip,
      error,
    };
  }

  async function resolve(result: DocResult, version: TargetVersion) {
    if (busy || locked) return;
    const id = ++active;
    busy = true;
    notice = null;
    try {
      const { target, mainRevision, open } = await commands.searchTargetResolve(
        {
          hit: result.hit,
          version,
        },
      );
      if (active !== id) return;
      // Studio xác nhận revision trước khi đặt con trỏ, cả khi P-C15 trả đầu Doc.
      if (open) {
        onopen(open);
        return;
      }
      if (target.status === "khop") {
        const old =
          version === "hit_revision" && target.revision_id !== mainRevision;
        notice = explanation(
          version === "main_tip" ? "tip" : old ? "old" : "matched",
          old,
        );
      } else if (target.status === "ban_cu_da_don") {
        notice = explanation("pruned", true);
      } else if (target.status === "bi_xoa") {
        notice = explanation("deleted", false, true);
      } else {
        notice = explanation("changed");
      }
      notice.revision = target.revision_id ?? undefined;
      if (target.position?.kind === "segment")
        notice.position = target.position;
    } catch (error) {
      if (active === id)
        notice =
          isAppError(error) && error.code === "notfound.object"
            ? explanation("moved", version === "hit_revision", true)
            : explanation("error", false, true);
    } finally {
      if (active === id) busy = false;
    }
  }
</script>

<section
  class="preview"
  class:stale
  aria-label={t("search.preview.label")}
  data-search-preview
>
  <div class="header" data-preview-header>
    <strong>{t("search.preview.read_only")}</strong>
    {#if row?.kind === "wiki"}<span>{t("search.source.wiki")}</span>
    {:else if current}<span>{t("search.preview.snapshot")}</span>{/if}
    <span class="spacer"></span>
    {#if current && length > 1}
      {#snippet previous()}‹{/snippet}
      {#snippet next()}›{/snippet}
      <span class="steps">
        <Button
          iconOnly
          icon={previous}
          label={t("search.preview.previous_segment")}
          atLimit={position <= 0}
          onclick={() => onsegment(-1)}
        />
        {#if complete}<span>
            {t("search.preview.segment", {
              current: position + 1,
              total: length,
            })}
          </span>{/if}
        <Button
          iconOnly
          icon={next}
          label={t("search.preview.next_segment")}
          atLimit={position >= length - 1}
          onclick={() => onsegment(1)}
        />
      </span>
    {/if}
  </div>

  {#if notice}
    <div
      class="outcome"
      class:error={notice.error}
      role="status"
      data-opened-revision={notice.revision}
      data-opened-segment={notice.position?.segment_key}
      data-opened-offset={notice.position?.offset_utf16}
    >
      <strong>{notice.title}</strong>
      <span>{notice.description}</span>
      <div class="actions">
        <Button
          label={t("search.target.stay")}
          onclick={() => {
            notice = null;
            onstay();
          }}
        />
        {#if notice.tip && current}
          <Button
            label={t("search.target.open_tip")}
            {busy}
            onclick={() => current && void resolve(current, "main_tip")}
          />
        {/if}
      </div>
    </div>
  {/if}

  <!-- svelte-ignore a11y_no_noninteractive_tabindex (Vùng cuộn cần nhận tiêu điểm để ← → và ↑ ↓ có tác dụng.) -->
  <div
    class="body"
    role="group"
    tabindex="0"
    aria-label={t("search.preview.text")}
  >
    {#if current}
      <h2>{docTitle(current)}</h2>
      {#if path}<p class="path">{path}</p>{/if}
      {#each shownPassages as { key, text, hit, gapBefore } (key)}
        {@const selected = current === hit}
        {#if gapBefore !== null}
          <p class="path" data-preview-gap>
            {t("search.preview.gap", { number: gapBefore })}
          </p>
        {/if}
        <p
          class:current={selected}
          class:beside={!hit}
          data-current-segment={selected ? "" : undefined}
          data-beside={hit ? undefined : ""}
        >
          {#if hit}
            <Highlight {text} range={hit.hit.match_utf16} current={selected} />
          {:else}
            {text}
          {/if}
        </p>
      {/each}
      {#if current.match !== "accented"}
        <p class="path">{t(`search.preview.${current.match}`)}</p>
      {/if}
      {#if notice?.position}
        {@const number = segmentNumber(notice.position.segment_key)}
        {#if number !== null}
          <p class="path">
            {t("search.preview.resolved_position", {
              number,
              offset: notice.position.offset_utf16,
            })}
          </p>
        {/if}
      {/if}
    {:else if row?.kind === "wiki"}
      <h2><Highlight text={row.title} range={nameRanges(row)} /></h2>
      {#if row.profile.typeCode}
        <p class="path">{typeTitle(row.profile.typeCode)}</p>
      {/if}
      <p>{row.profile.summary}</p>
      <dl>
        <dt>
          {isNameMatch(row)
            ? t("search.preview.matched_name")
            : (placeLabel(row) ?? t("search.results.match_content"))}
          {#if row.match.section_hidden}
            · {t("search.results.section_hidden")}
          {/if}
        </dt>
        <dd>
          <Highlight text={row.match.excerpt} range={row.match.matches_utf16} />
        </dd>
        <dt>{t("search.preview.aliases")}</dt>
        <dd>
          {row.profile.aliases.join(", ") || t("search.preview.no_aliases")}
        </dd>
      </dl>
      {#if profileOpen}<p class="path" role="status">
          {t("search.preview.profile_open")}
        </p>{/if}
    {:else if row?.kind === "volume"}
      <h2>{row.title || t("search.results.no_volume")}</h2>
      {#if storyTitle}<p class="path">{storyTitle}</p>{/if}
      {#if volumeFacts.length}
        <dl>
          {#each volumeFacts as { label, value } (label)}
            <dt>{label}</dt>
            <dd>{value}</dd>
          {/each}
        </dl>
      {/if}
    {:else}
      <p class="path">{t("search.preview.choose")}</p>
    {/if}
  </div>
  <div class="footer">
    {#if current}
      <Button
        variant="primary"
        label={t("search.target.open_hit")}
        {busy}
        atLimit={locked}
        onclick={() => current && void resolve(current, "hit_revision")}
      />
      <button
        type="button"
        class="link"
        aria-disabled={busy || locked}
        onclick={() => current && void resolve(current, "main_tip")}
      >
        {t("search.target.open_tip")}
      </button>
    {:else if row?.kind === "wiki"}
      <Button
        variant="primary"
        label={t("search.preview.open_profile")}
        atLimit={locked}
        onclick={() => row?.kind === "wiki" && openProfile(row)}
      />
      {#if commands.searchesAliases}
        <button
          type="button"
          class="link"
          aria-disabled={locked}
          onclick={() => !locked && row?.kind === "wiki" && onmentions(row)}
        >
          {t("search.preview.mentions")}
        </button>
      {/if}
    {:else if firstChapter}
      <Button
        variant="primary"
        label={t("search.preview.open_chapters")}
        atLimit={locked}
        onclick={() => onchapter(firstChapter.key)}
      />
    {/if}
    <span class="spacer"></span>
    {#if row}
      {#snippet previousResult()}↑{/snippet}
      {#snippet nextResult()}↓{/snippet}
      <span class="steps">
        <Button
          iconOnly
          icon={previousResult}
          label={t("search.preview.previous_result")}
          atLimit={first}
          onclick={() => onresult(-1)}
        />
        <Button
          iconOnly
          icon={nextResult}
          label={t("search.preview.next_result")}
          atLimit={last}
          onclick={() => onresult(1)}
        />
      </span>
    {/if}
  </div>
</section>

<style>
  .preview {
    display: flex;
    flex-direction: column;
    min-inline-size: 0;
    min-block-size: 0;
    overflow: hidden;
    background: var(--color-paper);
    border: var(--border-width) solid var(--color-line);
    border-radius: var(--radius-panel);
  }
  .header,
  .footer {
    display: flex;
    align-items: center;
    flex-wrap: wrap;
    gap: var(--space-2);
    padding-inline: var(--space-3);
    background: var(--color-paper);
    font-size: var(--font-size-secondary);
    color: var(--color-text-muted);
  }
  .header {
    padding-block: calc(var(--space-1) + var(--border-width));
    box-sizing: border-box;
    min-block-size: calc(var(--space-6) + var(--space-3));
    border-block-end: var(--border-width) solid var(--color-line);
  }
  .stale .body {
    opacity: 0.55;
  }
  /* Cụm nút và số không gãy hàng. */
  .steps {
    display: inline-flex;
    flex: none;
    align-items: center;
    gap: var(--space-2);
    white-space: nowrap;
  }
  .header strong {
    color: var(--color-text);
  }
  .spacer {
    flex: 1;
  }
  .body {
    flex: 1;
    min-block-size: 0;
    overflow: auto;
    padding: calc(var(--space-4) + var(--space-1))
      calc(var(--space-5) + var(--space-1));
    font-family: var(--font-writing);
    font-size: calc(var(--font-size-body) + var(--space-1) / 2);
    line-height: 1.7;
    overflow-wrap: anywhere;
  }
  .body:focus-visible,
  .link:focus-visible {
    outline: var(--focus-ring-width) solid var(--color-focus);
    outline-offset: calc(-1 * var(--focus-ring-width));
  }
  .body h2 {
    margin: 0 0 var(--space-1);
    font-size: calc(var(--font-size-body) + var(--space-2));
    font-weight: var(--font-weight-medium);
    line-height: 1.3;
  }
  .body p {
    margin-block: 0 var(--space-3);
  }
  .body .current {
    padding: var(--space-1) var(--space-2);
    border-inline-start: var(--focus-ring-width) solid var(--color-accent);
    border-radius: var(--radius-control);
    background: var(--color-selected);
  }
  .body .beside {
    color: var(--color-text-muted);
    white-space: pre-line;
  }
  .path,
  dl {
    color: var(--color-text-muted);
    font-family: var(--font-ui);
    font-size: var(--font-size-secondary);
  }
  dl {
    display: grid;
    grid-template-columns: auto minmax(0, 1fr);
    gap: var(--space-1) var(--space-3);
  }
  dd {
    margin: 0;
  }
  .footer {
    padding-block: var(--space-2);
    border-block-start: var(--border-width) solid var(--color-line);
  }
  .link {
    padding: 0;
    border: 0;
    background: transparent;
    color: var(--color-accent);
    font: inherit;
    text-align: start;
    text-decoration: underline;
    cursor: pointer;
  }
  .link[aria-disabled="true"] {
    color: var(--color-text-muted);
    cursor: default;
  }
  .outcome {
    display: grid;
    gap: var(--space-1);
    margin: var(--space-2) var(--space-3) 0;
    padding: var(--space-2) var(--space-3);
    border: var(--border-width) solid var(--color-accent);
    border-radius: var(--radius-control);
    background: var(--color-bg);
    font-size: var(--font-size-secondary);
  }
  .outcome.error {
    border-color: var(--color-error);
    background: var(--color-error-bg);
    color: var(--color-error);
  }
  .actions {
    display: flex;
    flex-wrap: wrap;
    justify-content: flex-end;
    gap: var(--space-2);
  }
</style>
