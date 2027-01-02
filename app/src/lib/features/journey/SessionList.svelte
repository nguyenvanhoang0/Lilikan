<!-- Mục Phiên trên kho thật (phiếu P-F49; A26 `.jr`): tự đọc phiên của kỳ đã lọc ở lõi, nên đang tải và lỗi không ảnh
     hưởng mục khác. Phiên đang mở đứng đầu, rồi mới nhất trước; khoảng tắt ghi đứng đúng chỗ theo ngày; nạp thêm khi
     cuộn tới cuối. Hàng đã nạp không bị gỡ nên hàng đang focus không mất. -->
<script lang="ts">
  import { tick, untrack } from "svelte";
  import { SvelteMap } from "svelte/reactivity";
  import { t } from "../../i18n/translate";
  import type { JourOutputDay } from "../../types/gen/JourOutputDay";
  import type { JourSession } from "../../types/gen/JourSession";
  import type { JourSessionDoc } from "../../types/gen/JourSessionDoc";
  import Button from "../../ui/basic/Button.svelte";
  import EmptyState from "../../ui/basic/EmptyState.svelte";
  import LoadingState from "../../ui/basic/LoadingState.svelte";
  import {
    periodRange,
    periodWith,
    SESSION_BATCH,
    sessionDocs,
    sessionRows,
    type DocPlace,
    type JourneyDoc,
    type ReadSessions,
    type SessionPage,
    type SessionRequest,
  } from "./journey";
  import {
    dayLabel,
    docShort,
    docTitle,
    emptyDayText,
    formatNumber,
    periodLabel,
    rangeSentence,
    sessionMinutes,
    sessionTime,
  } from "./labels";
  import SessionNoteList from "./SessionNoteList.svelte";
  import type { SessionNotes } from "./session-notes.svelte";

  // Tên bài kể ra ở một hàng; còn lại gộp thành «và N bài khác».
  const SHOWN_DOCS = 3;
  // Khoảng trắng ở cuối khối bị bộ dịch bỏ nếu viết thẳng.
  const SEPARATOR = ", ";

  interface Props {
    request: SessionRequest;
    read: ReadSessions;
    today: string;
    // Ngày đang xem, mở từ hàng của Sản lượng.
    day?: JourOutputDay;
    // Bài đang thuộc Truyện này.
    docs: readonly JourneyDoc[];
    story_title: string;
    // Bài không có trong `docs`.
    place: (doc: JourSessionDoc) => Promise<DocPlace>;
    notes: SessionNotes;
    // Lý do không ghi được.
    locked?: string;
    // Phiên cần đưa tới khi mở màn; không có trong phạm vi thì nhờ nơi gọi mở rộng.
    target?: string;
    ontarget: (found: boolean) => void;
    onopendoc: (doc: JourSessionDoc, title: string) => void;
    // Xem kỳ kết thúc ở ngày này.
    onperiod: (through: string | null) => void;
    onreset: () => void;
    backLabel: string;
    onback: () => void;
    // Nút vừa bấm đã biến mất, trả tiêu điểm về đầu trang.
    onrestored: () => void;
  }

  let {
    request,
    read,
    today,
    day,
    docs,
    story_title,
    place,
    notes,
    locked,
    target,
    ontarget,
    onopendoc,
    onperiod,
    onreset,
    backLabel,
    onback,
    onrestored,
  }: Props = $props();

  let page = $state.raw<SessionPage>();
  let failed = $state(false);
  let failure = $state<HTMLDivElement>();
  let list = $state<HTMLUListElement>();
  let end = $state<HTMLDivElement>();
  let limit = $state(SESSION_BATCH);
  // Vắng: đang đọc; `unread`: đọc lỗi.
  const places = new SvelteMap<string, DocPlace | "unread">();
  // Chỉ lượt đọc mới nhất được hiện.
  let turn = 0;

  const sessions = $derived(
    [...(page?.sessions ?? [])].sort((a, b) => Number(b.open) - Number(a.open)),
  );
  const rows = $derived(sessionRows(sessions, page?.gaps ?? [], limit));

  async function load(wanted: SessionRequest): Promise<void> {
    const own = ++turn;
    failed = false;
    page = undefined;
    limit = SESSION_BATCH;
    try {
      const result = await read(wanted);
      if (own === turn) {
        show(result);
        await reveal();
      }
    } catch {
      if (own === turn) failed = true;
    }
  }

  function show(result: SessionPage): void {
    // Tên bài đọc lỗi ở lượt trước được đọc lại cùng danh sách mới.
    for (const [doc, found] of places)
      if (found === "unread") places.delete(doc);
    page = result;
  }

  // Tab hiện ra lại: danh sách đang có đứng yên tới khi đọc xong, lượt đọc ngầm hỏng thì giữ nguyên (P-F51).
  export async function refresh(): Promise<void> {
    if (!page) return;
    const own = ++turn;
    try {
      const result = await read(request);
      if (own === turn) show(result);
    } catch {
      // Giữ danh sách đang có.
    }
  }

  $effect(() => {
    const wanted = request;
    untrack(() => void load(wanted));
    return () => {
      turn++;
    };
  });

  async function retry(): Promise<void> {
    await load(request);
    await tick();
    const doc = globalThis.document;
    // Tác giả đã sang chỗ khác trong lúc đọc thì không kéo tiêu điểm về.
    if (doc.activeElement !== doc.body) return;
    if (failed) failure?.querySelector("button")?.focus();
    else if (page) onrestored();
  }

  async function reveal(): Promise<void> {
    if (target === undefined) return;
    const wanted = target;
    const index = sessions.findIndex((item) => item.session_id === wanted);
    ontarget(index >= 0);
    if (index < 0) return;
    limit = Math.max(limit, index + 1);
    await tick();
    const row = list?.querySelector<HTMLElement>(`[data-session="${wanted}"]`);
    row?.scrollIntoView({ block: "center" });
    row?.focus({ preventScroll: true });
  }

  const key = (doc: JourSessionDoc) => `${doc.story_id ?? ""}/${doc.doc_id}`;

  const placeOf = (doc: JourSessionDoc) =>
    docs.find((item) => item.doc_id === doc.doc_id) ?? places.get(key(doc));

  // Chỉ tra tên bài và đọc ghi chú của các hàng đã nạp. Ghi chú của mỗi phiên đọc một lần, còn tên bài thì tra lại khi
  // chưa có; `place` tự gộp các lượt tra trùng đang chờ.
  const looked: Record<string, true> = {};
  function prepare(session: JourSession): void {
    if (!looked[session.session_id]) {
      looked[session.session_id] = true;
      if (session.note_count > 0) void notes.load(session.session_id);
    }
    for (const doc of sessionDocs(session).slice(0, SHOWN_DOCS))
      if (placeOf(doc) === undefined)
        void place(doc).then(
          (found) => places.set(key(doc), found),
          () => places.set(key(doc), "unread"),
        );
  }

  $effect(() => {
    const shown = sessions.slice(0, limit);
    untrack(() => shown.forEach(prepare));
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

  // Bài viết lúc còn là bản thảo độc lập, nay thuộc Truyện này (P-C44).
  const writtenAsDraft = (session: JourSession): boolean =>
    session.docs.some(
      (doc) =>
        doc.story_id === null &&
        docs.some((item) => item.doc_id === doc.doc_id),
    );

  // Ở «Tất cả», hàng nói bài thuộc Truyện nào.
  function homes(session: JourSession): string {
    const names = sessionDocs(session)
      .map(placeOf)
      .filter((doc) => typeof doc === "object")
      .map((doc) =>
        docs.includes(doc)
          ? story_title
          : doc.story_id === null
            ? t("journey.scope.standalone")
            : (doc.story_title ?? ""),
      );
    return [...new Set(names.filter(Boolean))].join(", ");
  }

  async function seeNearest(through: string): Promise<void> {
    onperiod(periodWith(today, through));
    await tick();
    onrestored();
  }
</script>

{#snippet docName(doc: JourSessionDoc, alone: boolean)}
  {@const found = placeOf(doc)}
  {#if typeof found === "object"}
    {@const title = docTitle(found)}
    <button
      type="button"
      class="link"
      {title}
      onclick={() => onopendoc(doc, title)}
    >
      {alone ? title : docShort(found)}
    </button>
  {:else if found}
    <b>{t(`journey.doc.${found}`)}</b>
  {:else}
    <b aria-busy="true">…</b>
  {/if}
{/snippet}

{#if failed}
  <div bind:this={failure}>
    <p role="alert">{t("journey.failure")}</p>
    <Button label={t("journey.retry")} onclick={() => void retry()} />
  </div>
{:else if !page}
  <div aria-busy="true"><LoadingState /></div>
{:else if day && !sessions.length}
  <p class="lead">
    {day.status === "unmeasured"
      ? t("journey.day.unmeasured")
      : emptyDayText(day.amounts)}
  </p>
{:else if page.blank && !page.gaps?.length}
  <EmptyState
    title={t("journey.first.title")}
    description={t("journey.first.text")}
  >
    {#snippet actions()}
      <Button label={backLabel} onclick={onback} />
    {/snippet}
  </EmptyState>
{:else}
  {#if sessions.length}
    {#if !day}<p class="lead">{rangeSentence(request)}</p>{/if}
  {:else if page.nearest}
    {@const nearest = page.nearest}
    <div class="empty">
      <p>
        {t("journey.sessions.none", { day: dayLabel(nearest, today) })}
      </p>
      <Button
        label={t("journey.sessions.see_period", {
          period: periodLabel(periodRange(today, periodWith(today, nearest))),
        })}
        onclick={() => void seeNearest(nearest)}
      />
    </div>
  {:else if !page.blank}
    <EmptyState title={t("journey.no_match.title")}>
      {#snippet actions()}
        <!-- Đang ở phạm vi mặc định thì đặt lại bộ lọc không đổi được gì. -->
        {#if request.scope === "story"}
          <Button label={backLabel} onclick={onback} />
        {:else}
          <Button label={t("journey.no_match.action")} onclick={onreset} />
        {/if}
      {/snippet}
    </EmptyState>
  {/if}
  {#if !page.gaps}<p class="lead">{t("journey.sessions.gaps_failure")}</p>{/if}
  <ul aria-label={t("journey.tab.sessions")} bind:this={list}>
    {#each rows as row (row.key)}
      {#if row.kind === "gap"}
        <li class="gap">
          <span class="day">{periodLabel(row.gap)}</span>
          <span class="text">
            <b>{t("journey.unmeasured")}</b>
            <small>{t("journey.sessions.recording_off")}</small>
          </span>
          <span class="number" aria-hidden="true">—</span>
        </li>
      {:else}
        {@const session = row.session}
        {@const time = sessionTime(session)}
        {@const all = sessionDocs(session)}
        <li data-session={session.session_id} tabindex="-1">
          <span class="day">{time}</span>
          <span class="text">
            <span class="docs">
              {#each all.slice(0, SHOWN_DOCS) as doc, index (key(doc))}{#if index > 0}{SEPARATOR}{/if}{@render docName(
                  doc,
                  all.length === 1,
                )}{:else}<b>{t("journey.doc.gone")}</b>{/each}
              {#if all.length > SHOWN_DOCS}
                {t("journey.sessions.more_docs", {
                  count: all.length - SHOWN_DOCS,
                })}
              {/if}
            </span>
            {#if writtenAsDraft(session)}
              <small>{t("journey.sessions.as_draft")}</small>
            {/if}
            {#if request.scope === "all" && homes(session)}
              <small>{homes(session)}</small>
            {/if}
            {#if session.active_ms === 0}
              <small>{t("journey.sessions.zero")}</small>
            {/if}
            <SessionNoteList
              book={notes}
              session_id={session.session_id}
              {time}
              {locked}
            />
          </span>
          <span class="number">
            {session.active_ms === null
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
{/if}

<style>
  .lead,
  .empty {
    margin: var(--space-2) 0;
    color: var(--color-text-muted);
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
  }

  .empty {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-2) var(--space-3);
  }

  p {
    margin: 0;
  }

  /* Cột giờ rộng hơn 120 px của bản sao (A26 `.jr`) để «03/12 · 23:48–~00:13 hôm sau» ở một dòng, và nở theo chữ vì bề
     rộng của phông dự phòng mỗi máy một khác. Các hàng dùng chung cột nên tên bài vẫn thẳng hàng; cột đầu gồm cả lề
     trái 12 px của hàng. */
  ul {
    display: grid;
    grid-template-columns:
      minmax(calc(var(--space-6) * 6 + var(--space-3)), max-content)
      minmax(0, 1fr)
      auto;
    column-gap: var(--space-3);
    margin: 0;
    padding: 0;
    list-style: none;
  }

  /* A26 `.jr`: hàng cao ít nhất 50 px. */
  li {
    display: grid;
    grid-column: 1 / -1;
    grid-template-columns: subgrid;
    align-items: center;
    min-block-size: calc(var(--space-7) + 2px);
    padding: var(--space-1) var(--space-3);
    border-block-end: var(--border-width) solid var(--color-line);
  }

  li:focus-visible {
    outline: var(--focus-ring-width) solid var(--color-focus);
    outline-offset: calc(var(--focus-ring-width) * -1);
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

  .day {
    white-space: nowrap;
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
    min-inline-size: var(--space-5);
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
