<!-- Mục Phiên (phiếu P-B72; A26 `.jr`): phiên mới nhất trước, khoảng tắt ghi đứng đúng chỗ theo ngày, nạp thêm khi cuộn
     tới cuối. Hàng đã nạp không bị gỡ nên hàng đang focus không mất. -->
<script lang="ts">
  import { t } from "../../i18n/translate";
  import Button from "../../ui/basic/Button.svelte";
  import {
    SESSION_BATCH,
    sessionDoc,
    sessionRows,
    writtenAsDraft,
    type DayRange,
    type JourneyData,
    type JourneyLink,
    type JourneySession,
  } from "./journey";
  import {
    backLabel,
    docTitle,
    formatNumber,
    rangeLabel,
    sessionDetail,
    sessionMinutes,
    sessionTime,
  } from "./labels";

  interface Props {
    onvisible?: (sessions: readonly JourneySession[]) => void;
    data: JourneyData;
    // Bỏ trống khi màn đang xem một ngày, dòng «Đang xem …» đứng thay.
    lead?: string;
    sessions: readonly JourneySession[];
    gaps: readonly DayRange[];
    onopen?: (link: JourneyLink) => void;
  }

  let { onvisible, data, lead, sessions, gaps, onopen }: Props = $props();

  let limit = $state(SESSION_BATCH);
  let end = $state<HTMLDivElement>();
  const rows = $derived(sessionRows(sessions, gaps, limit));

  $effect(() => {
    onvisible?.(sessions.slice(0, limit));
  });
  // Dựng lại bộ theo dõi sau mỗi lần nạp: cuối danh sách vẫn còn trong khung nhìn thì nạp tiếp ngay.
  $effect(() => {
    if (!end || limit >= sessions.length) return;
    const observer = new IntersectionObserver((entries) => {
      if (entries.some((entry) => entry.isIntersecting)) limit += SESSION_BATCH;
    });
    observer.observe(end);
    return () => observer.disconnect();
  });
</script>

{#if lead}<p class="lead">{lead}</p>{/if}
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
        <span class="day">{sessionTime(session, data.today)}</span>
        <span class="text">
          {#if onvisible}<b>
              {docTitle(doc)}
            </b>{:else if session.revision.available}
            <button
              type="button"
              class="link"
              onclick={() =>
                onopen?.({ kind: "revision", session_id: session.session_id })}
            >
              {docTitle(doc)}
            </button>
          {:else}
            <b>{docTitle(doc)}</b>
          {/if}
          {#if writtenAsDraft(data, session)}
            <small>{t("journey.sessions.as_draft")}</small>
          {/if}
          {#if onvisible}
            {#each session.notes ?? [] as note (note.note_no)}<small>
                {note.body}
              </small>{/each}
            {#if session.targets.some((target) => !target.available)}<small>
                {t("journey.sessions.no_revision")}
              </small>{/if}
          {:else}
            <small>{sessionDetail(data, session)}</small>
            {#if !session.revision.available && doc}
              <Button
                label={backLabel(doc)}
                onclick={() => onopen?.({ kind: "doc", doc_id: doc.doc_id })}
              />
            {/if}
          {/if}
        </span>
        <span class="number">
          {onvisible && session.active_ms === null
            ? t("journey.unmeasured")
            : sessionMinutes(session)}
        </span>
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
