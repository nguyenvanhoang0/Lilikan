<!-- Mục Phiên của màn mẫu (phiếu P-B72; A26 `.jr`): lọc trên bộ mẫu, giữ nút mở bản đã ghi của bản sao. Kho thật dùng
     `SessionList.svelte`. -->
<script lang="ts">
  import { t } from "../../i18n/translate";
  import Button from "../../ui/basic/Button.svelte";
  import EmptyState from "../../ui/basic/EmptyState.svelte";
  import {
    periodRange,
    SESSION_BATCH,
    sessionRows,
    shownDay,
    type JourneyDoc,
    type JourneyFilter,
    type JourneyLink,
  } from "./journey";
  import {
    docTitle,
    emptyDayText,
    formatNumber,
    rangeLabel,
    rangeSentence,
    sessionMinutes,
    sessionTime,
  } from "./labels";
  import {
    gapsIn,
    sessionDoc,
    sessionsIn,
    type SampleData,
    type SampleSession,
  } from "./sample-rules";

  interface Props {
    data: SampleData;
    filter: JourneyFilter;
    first: boolean;
    onopen: (link: JourneyLink) => void;
    onreset: () => void;
    onback: () => void;
  }

  let { data, filter, first, onopen, onreset, onback }: Props = $props();

  let limit = $state(SESSION_BATCH);
  let end = $state<HTMLDivElement>();
  const sessions = $derived(sessionsIn(data, filter));
  const gaps = $derived(gapsIn(data, filter));
  const day = $derived(shownDay(data.today, filter));
  const rows = $derived(sessionRows(sessions, gaps, limit));

  // Dựng lại bộ theo dõi sau mỗi lần nạp: cuối danh sách vẫn còn trong khung nhìn thì nạp tiếp ngay.
  $effect(() => {
    if (!end || limit >= sessions.length) return;
    const observer = new IntersectionObserver((entries) => {
      if (entries.some((entry) => entry.isIntersecting)) limit += SESSION_BATCH;
    });
    observer.observe(end);
    return () => observer.disconnect();
  });

  // Dòng phụ của hàng phiên: ghi chú, lý do thiếu số, rồi mốc.
  function detail(session: SampleSession): string {
    if (!session.revision.available) return t("journey.sessions.no_revision");
    if (session.note) return session.note;
    if (session.active_ms === 0) return t("journey.sessions.zero");
    if (sessionDoc(data, session)?.story_id === null)
      return t("journey.scope.standalone");
    return session.revision.version_label
      ? t("journey.sessions.revision", {
          version: session.revision.version_label,
        })
      : t("journey.sessions.saved_revision");
  }

  const backLabel = (doc: JourneyDoc): string =>
    doc.chapter_no === null
      ? t("journey.sessions.to_doc")
      : t("journey.sessions.to_chapter", { number: doc.chapter_no });
</script>

{#if day && !sessions.length && !gaps.length}
  <p class="lead">{emptyDayText(day.amounts)}</p>
{:else if first}
  <EmptyState
    title={t("journey.first.title")}
    description={t("journey.first.text")}
  >
    {#snippet actions()}
      <Button label={t("journey.back")} onclick={onback} />
    {/snippet}
  </EmptyState>
{:else if !sessions.length && !gaps.length}
  <EmptyState title={t("journey.no_match.title")}>
    {#snippet actions()}
      <Button label={t("journey.no_match.action")} onclick={onreset} />
    {/snippet}
  </EmptyState>
{:else}
  {#if !day}
    <p class="lead">{rangeSentence(periodRange(data.today, filter.through))}</p>
  {/if}
  <ul aria-label={t("journey.tab.sessions")}>
    {#each rows as row (row.key)}
      {#if row.kind === "gap"}
        <li class="gap">
          <span class="day">{rangeLabel(row.gap, data.today)}</span>
          <span class="text">
            <b>{t("journey.unmeasured")}</b>
            <small>{t("journey.sessions.recording_off")}</small>
          </span>
          <span class="number" aria-hidden="true">—</span>
        </li>
      {:else}
        {@const session = row.session}
        {@const doc = sessionDoc(data, session)}
        <li>
          <span class="day">{sessionTime(session)}</span>
          <span class="text">
            {#if session.revision.available}
              <button
                type="button"
                class="link"
                onclick={() =>
                  onopen({ kind: "revision", session_id: session.session_id })}
              >
                {docTitle(doc)}
              </button>
            {:else}
              <b>{docTitle(doc)}</b>
            {/if}
            <small>{detail(session)}</small>
            {#if !session.revision.available && doc}
              <Button
                label={backLabel(doc)}
                onclick={() => onopen({ kind: "doc", doc_id: doc.doc_id })}
              />
            {/if}
          </span>
          <span class="number">{sessionMinutes(session)}</span>
        </li>
      {/if}
    {/each}
  </ul>
  <div bind:this={end}></div>
  {#if sessions.length > SESSION_BATCH}
    <p class="lead">
      {t("journey.sessions.many", { count: formatNumber(sessions.length) })}
    </p>
  {/if}
{/if}

<style>
  .lead {
    margin: var(--space-2) 0;
    color: var(--color-text-muted);
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
  }

  ul {
    margin: 0;
    padding: 0;
    list-style: none;
  }

  /* A26 `.jr`: cột ngày 120 px, hàng cao ít nhất 50 px. */
  li {
    display: grid;
    grid-template-columns:
      calc(var(--space-6) * 4 - var(--space-2)) minmax(0, 1fr)
      auto;
    align-items: center;
    gap: var(--space-3);
    min-block-size: calc(var(--space-7) + 2px);
    padding: var(--space-1) var(--space-3);
    border-block-end: var(--border-width) solid var(--color-line);
  }

  .gap {
    color: var(--color-text-muted);
    font-style: italic;
  }

  .day,
  small {
    color: var(--color-text-muted);
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
  }

  .text {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    min-inline-size: 0;
    overflow-wrap: anywhere;
  }

  b {
    font-weight: var(--font-weight-strong);
  }

  .number {
    text-align: end;
    font-variant-numeric: tabular-nums;
    font-size: var(--font-size-secondary);
  }

  .link {
    min-block-size: var(--space-5);
    padding: 0;
    border: 0;
    background: none;
    color: var(--color-accent);
    font: inherit;
    font-weight: var(--font-weight-strong);
    text-align: start;
    text-decoration: underline;
    text-underline-offset: 2px;
    cursor: pointer;
  }

  .link:focus-visible {
    outline: var(--focus-ring-width) solid var(--color-focus);
    outline-offset: var(--focus-ring-width);
  }
</style>
