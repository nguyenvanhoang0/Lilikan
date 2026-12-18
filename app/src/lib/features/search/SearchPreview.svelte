<script lang="ts">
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
  import { segmentNumber, type ResultRow, type WikiRow } from "./results";

  interface Props {
    commands: SearchCommands;
    row: ResultRow | undefined;
    segment: number;
    chapterCounts: boolean;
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
    open?: SearchOpenTarget;
    position?: { segment_key: string; offset_utf16: number };
  };

  const current = $derived(
    row && "hits" in row ? row.hits[segment] : undefined,
  );
  const length = $derived(row && "hits" in row ? row.hits.length : 0);
  let busy = $state(false);
  let notice = $state<OpenNotice | null>(null);
  let active = 0;
  let profileOpen = $state(false);

  $effect(() => {
    // Đích đến muộn của lựa chọn cũ không được đổi khung xem đang mở.
    void row;
    void segment;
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
    if (busy) return;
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
      // P-C15 giữ khop cho mốc cũ khi mốc đó còn đọc được; tip mới báo da_doi.
      if (target.status === "khop") {
        if (open) {
          onopen(open);
          return;
        }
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
        if (open?.position.kind === "segment") notice.open = open;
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

<section class="preview" aria-label={t("search.preview.label")}>
  <div class="header" data-preview-header>
    <strong>{t("search.preview.read_only")}</strong>
    {#if row?.kind === "wiki"}<span>{t("search.source.wiki")}</span>
    {:else if current}<span>{t("search.preview.snapshot")}</span>{/if}
    <span class="spacer"></span>
    {#if current}
      {#snippet previous()}‹{/snippet}
      {#snippet next()}›{/snippet}
      <Button
        iconOnly
        icon={previous}
        label={t("search.preview.previous_segment")}
        disabled={segment === 0}
        onclick={() => onsegment(-1)}
      />
      <span>
        {t("search.preview.segment", { current: segment + 1, total: length })}
      </span>
      <Button
        iconOnly
        icon={next}
        label={t("search.preview.next_segment")}
        disabled={segment >= length - 1}
        onclick={() => onsegment(1)}
      />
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
          onclick={() => (notice = null)}
        />
        {#if notice.open}
          {@const location = notice.open}
          <Button
            label={t("search.target.open_tip")}
            onclick={() => onopen(location)}
          />
        {:else if notice.tip && current}
          <Button
            label={t("search.target.open_tip")}
            {busy}
            onclick={() => current && void resolve(current, "main_tip")}
          />
        {/if}
      </div>
    </div>
  {/if}

  <div class="body">
    {#if current}
      <h2>{current.hit.title}</h2>
      <p class="path">
        {current.hit.volume_title ?? t(`search.doc_kind.${current.kind}`)}
      </p>
      {#if row && "hits" in row}
        {#each row.hits.slice(Math.max(0, segment - 1), segment + 2) as item (item.hit.segment_key)}
          {@const selected = current === item}
          <p
            class:current={selected}
            data-current-segment={selected ? "" : undefined}
          >
            <Highlight text={item.hit.excerpt} range={item.hit.match_utf16} />
          </p>
        {/each}
      {/if}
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
      <h2>{row.title}</h2>
      <p class="path">{typeTitle(row.profile.typeCode)}</p>
      <p>{row.profile.summary}</p>
      <dl>
        <dt>{t("search.preview.matched_name")}</dt>
        <dd>{row.name.matched_text}</dd>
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
      <p class="path">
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
      </p>
      <ul>
        {#each row.chapters as chapter (chapter.key)}
          <li>
            <button
              class="link"
              type="button"
              onclick={() => onchapter(chapter.key)}
            >
              {chapter.title}
            </button>
          </li>
        {/each}
      </ul>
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
        onclick={() => current && void resolve(current, "hit_revision")}
      />
      <button
        type="button"
        class="link"
        aria-disabled={busy}
        onclick={() => current && void resolve(current, "main_tip")}
      >
        {t("search.target.open_tip")}
      </button>
    {:else if row?.kind === "wiki"}
      <Button
        variant="primary"
        label={t("search.preview.open_profile")}
        onclick={() => (profileOpen = true)}
      />
      <button
        type="button"
        class="link"
        onclick={() => row?.kind === "wiki" && onmentions(row)}
      >
        {t("search.preview.mentions")}
      </button>
    {/if}
    <span class="spacer"></span>
    {#if row}
      {#snippet previousResult()}↑{/snippet}
      {#snippet nextResult()}↓{/snippet}
      <Button
        iconOnly
        icon={previousResult}
        label={t("search.preview.previous_result")}
        onclick={() => onresult(-1)}
      />
      <Button
        iconOnly
        icon={nextResult}
        label={t("search.preview.next_result")}
        onclick={() => onresult(1)}
      />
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
    background: var(--color-bg);
    font-size: var(--font-size-secondary);
    color: var(--color-text-muted);
  }
  .header {
    box-sizing: border-box;
    min-block-size: calc(var(--space-6) + var(--space-3));
    border-block-end: var(--border-width) solid var(--color-line);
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
    font-size: var(--font-size-writing);
    overflow-wrap: anywhere;
  }
  .body h2 {
    margin: 0 0 var(--space-1);
    font-size: var(--font-size-writing);
    font-weight: var(--font-weight-strong);
  }
  .body p {
    margin-block: 0 var(--space-3);
  }
  .body .current {
    padding: var(--space-1) var(--space-2);
    border-inline-start: var(--focus-ring-width) solid var(--color-accent);
    border-radius: var(--radius-control);
    background: var(--color-bg);
    --search-highlight: var(--color-selected);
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
