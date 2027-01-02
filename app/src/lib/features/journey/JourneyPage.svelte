<!-- Tab Hành trình viết (phiếu P-B72; A26 mục 2): Phiên, Cột mốc, Tiến độ, Sản lượng. Màn chỉ nhận dữ liệu và hàm xử lý
     qua props. -->
<script module lang="ts">
  // Cách xem Sản lượng nhớ trong lần mở app: trang bị gỡ mỗi khi tác giả rời đi. `$state` ở mô-đun giữ được qua các lần dựng.
  let withWiki = $state(false);
</script>

<script lang="ts">
  import { tick, type Snippet } from "svelte";
  import { t } from "../../i18n/translate";
  import type { JourOutputDay } from "../../types/gen/JourOutputDay";
  import type { ToastRequest } from "../../shell/toast";
  import type { ViewState } from "../../shell/view-state";
  import ViewStateNotice from "../../shell/ViewStateNotice.svelte";
  import Button from "../../ui/basic/Button.svelte";
  import EmptyState from "../../ui/basic/EmptyState.svelte";
  import LoadingState from "../../ui/basic/LoadingState.svelte";
  import SegmentedControl from "../../ui/basic/SegmentedControl.svelte";
  import Tabs from "../../ui/basic/Tabs.svelte";
  import Dropdown from "../../ui/overlay/Dropdown.svelte";
  import { isComposing } from "../../ui/overlay/keyboard";
  import {
    DEFAULT_FILTER,
    gapsIn,
    periodRange,
    scopeHasWiki,
    scopeVolume,
    sessionsIn,
    shownDay,
    stageTotals,
    volumeScope,
    type JourneyData,
    type JourneyFilter,
    type JourneyLink,
    type JourneyPeriodKey,
    type JourneyTab,
    type MilestoneAction,
    type ReadOutput,
  } from "./journey";
  import {
    dayLabel,
    emptyDayText,
    formatNumber,
    rangeLabel,
    rangeSentence,
    scopeName,
  } from "./labels";
  import MilestoneList from "./MilestoneList.svelte";
  import OutputView from "./OutputView.svelte";
  import SessionList from "./SessionList.svelte";
  import Stats from "./Stats.svelte";
  import type { WriteProblem } from "./write-problem";

  interface Props {
    live?: {
      goalButton: Snippet;
      goalLine: Snippet;
      visible: (sessions: JourneyData["sessions"]) => void;
      change: (period: JourneyPeriodKey) => void;
      loading: boolean;
      // Bỏ một lượt ghi cột mốc chưa rõ kết quả.
      refreshMilestones: () => void;
      // Đọc lỗi: câu lỗi và «Thử lại» đứng ở chỗ danh sách, `situation` là `loading`.
      failure?: Snippet;
      openToolset: () => void;
      // Nhật ký đang tắt ghi ở Thư viện hay ở Truyện này; lối bật lại (phiếu P-F51, phần 2).
      recordingOff: "library" | "story" | null;
      openRecording: () => void;
      showUndo: (request: ToastRequest) => void;
    };
    // Trong tab của Soạn thảo: không có đầu trang, Esc do Soạn thảo lo (A1.2 #119).
    embedded?: boolean;
    data: JourneyData;
    situation: ViewState;
    tab?: JourneyTab;
    filter?: JourneyFilter;
    readOutput: ReadOutput;
    now: () => number;
    onaction: (action: MilestoneAction) => void | Promise<WriteProblem | null>;
    // Mở bản đã ghi, tài liệu, trang Tiến độ, Cài đặt.
    onopen?: (link: JourneyLink) => void;
    onretry: () => void;
    // Quay lại vùng viết.
    onback: () => void;
  }

  let {
    live,
    embedded = false,
    data,
    situation,
    tab = $bindable("sessions"),
    filter = $bindable(DEFAULT_FILTER),
    readOutput,
    now,
    onaction,
    onopen,
    onretry,
    onback,
  }: Props = $props();

  const TABS: readonly JourneyTab[] = [
    "sessions",
    "milestones",
    "progress",
    "output",
  ];
  // Chưa có dữ liệu thì bộ lọc chưa có gì để lọc; đọc lỗi thì vẫn đổi được cho lần thử lại.
  const waiting = $derived(situation === "loading" && !live?.failure);
  const PERIODS: readonly JourneyPeriodKey[] = ["current", "previous"];

  let root: HTMLDivElement;
  let heading = $state<HTMLHeadingElement>();
  let wholePeriod = $state<HTMLDivElement>();

  const scopes = $derived([
    ...["all", "story"].map((value) => ({
      value,
      label: scopeName(data, value),
    })),
    ...data.volumes.map((volume) => ({
      value: volumeScope(volume.volume_id),
      label: volume.title,
    })),
    { value: "standalone", label: scopeName(data, "standalone") },
  ]);
  const periods = $derived(
    PERIODS.map((value) => ({
      value,
      label: rangeLabel(periodRange(data.today, value), data.today),
      disabled: waiting,
    })),
  );
  // Cột mốc và Tiến độ không theo kỳ.
  const hasPeriod = $derived(tab === "sessions" || tab === "output");
  const readable = $derived(
    !["first", "loading", "busy", "locked"].includes(situation),
  );
  const sessions = $derived(sessionsIn(data, filter));
  const gaps = $derived(gapsIn(data, filter));
  const day = $derived(shownDay(data.today, filter));
  // Tách riêng để dữ liệu khác của màn đổi thì không đọc lại Sản lượng.
  const today = $derived(data.today);
  const outputRequest = $derived({
    scope: filter.scope,
    ...periodRange(today, filter.period),
    include_wiki: withWiki && scopeHasWiki(filter.scope),
  });
  const stages = $derived(stageTotals(data, filter.scope));
  const currentDoc = $derived(
    data.docs.find((doc) => doc.doc_id === data.current_doc_id),
  );
  const progressLead = $derived(
    t("journey.progress.lead", {
      story: data.story_title,
      scope:
        scopeVolume(filter.scope) !== null
          ? scopeName(data, filter.scope)
          : t("journey.progress.whole_story"),
    }),
  );

  export function focusHeading(): void {
    (
      heading ??
      root.querySelector<HTMLElement>('[role="tab"][aria-selected="true"]')
    )?.focus();
  }

  async function retry() {
    onretry();
    await tick();
    // Nút vừa bấm biến mất cùng dải báo.
    const page = root?.ownerDocument;
    if (page && page.activeElement === page.body) focusHeading();
  }

  // Đổi phạm vi hoặc kỳ thì thôi lọc theo ngày.
  function setScope(scope: string) {
    filter = { scope, period: filter.period };
  }

  async function openDay(opened: JourOutputDay) {
    filter = { scope: filter.scope, period: filter.period, day: opened };
    tab = "sessions";
    // Hàng vừa bấm biến mất cùng mục Sản lượng.
    await tick();
    wholePeriod?.querySelector("button")?.focus();
  }

  async function showPeriod() {
    setScope(filter.scope);
    await tick();
    focusHeading();
  }

  async function resetFilter() {
    if (filter.period !== DEFAULT_FILTER.period)
      live?.change(DEFAULT_FILTER.period);
    filter = DEFAULT_FILTER;
    // Nút vừa bấm biến mất khi danh sách hiện lại.
    await tick();
    focusHeading();
  }

  // Esc ở gốc trang quay lại vùng viết. Hộp, menu và form tự nhận Esc của mình; phím giữ lì không đóng tiếp trang sau
  // khi vừa đóng hộp.
  function onWindowKeydown(event: KeyboardEvent): void {
    if (embedded) return;
    if (event.key !== "Escape" || event.defaultPrevented || event.repeat)
      return;
    if (isComposing(event)) return;
    const target = event.target;
    const doc = root.ownerDocument;
    // Menu mà mọi mục đều mờ không nhận focus nên không tự nhận Esc; đang mở lớp nào thì cũng không rời trang.
    if (
      doc.querySelector('dialog[open], [aria-haspopup][aria-expanded="true"]')
    )
      return;
    if (
      target === doc.body ||
      (target instanceof Element && root.contains(target))
    )
      onback();
  }
</script>

<svelte:window onkeydown={onWindowKeydown} />

{#snippet noMatch()}
  <EmptyState title={t("journey.no_match.title")}>
    {#snippet actions()}
      <Button label={t("journey.no_match.action")} onclick={resetFilter} />
    {/snippet}
  </EmptyState>
{/snippet}

{#snippet content()}
  {#if tab === "sessions"}
    {#if live && filter.scope === "story"}{@render live.goalLine()}{/if}
    {#if day}
      <div class="only-day" bind:this={wholePeriod}>
        <span>
          {t("journey.day.shown", { day: dayLabel(day.day, data.today) })}
        </span>
        <Button label={t("journey.day.whole_period")} onclick={showPeriod} />
      </div>
    {/if}
    {#if live?.loading}<div aria-busy="true"><LoadingState /></div>
    {:else if day && !sessions.length && !gaps.length}
      <p>{emptyDayText(day.amounts)}</p>
    {:else if situation === "first" || (live && !data.sessions.length)}
      <EmptyState
        title={t("journey.first.title")}
        description={t("journey.first.text")}
      >
        {#snippet actions()}<Button
            label={t(live && !embedded ? "journey.return" : "journey.back")}
            onclick={onback}
          />{/snippet}
      </EmptyState>
    {:else if sessions.length === 0 && gaps.length === 0}
      {@render noMatch()}
    {:else}
      <!-- Đổi bộ lọc thì nạp lại từ 24 phiên đầu. -->
      {#key filter}
        <SessionList
          onvisible={live?.visible}
          {data}
          lead={day
            ? undefined
            : rangeSentence(periodRange(data.today, filter.period), data.today)}
          {sessions}
          {gaps}
          {onopen}
        />
      {/key}
    {/if}
  {:else if tab === "milestones"}
    <MilestoneList
      {data}
      scope={filter.scope}
      showUndo={live?.showUndo}
      readonly={situation === "read_only" || situation === "off"}
      {now}
      {onaction}
      onrefresh={live?.refreshMilestones}
      onscope={setScope}
      onreset={resetFilter}
    />
  {:else if !live && onopen && tab === "progress"}
    {#if stages}
      <p>{progressLead}</p>
      <Stats
        items={stages.map((item) => ({
          value: formatNumber(item.count),
          label: t(`journey.stage.${item.stage}`),
        }))}
      />
      <div class="commands">
        {#if currentDoc}
          <Button
            label={currentDoc.chapter_no === null
              ? currentDoc.title
              : t("journey.progress.open_chapter", {
                  number: currentDoc.chapter_no,
                })}
            onclick={() => onopen?.({ kind: "doc", doc_id: currentDoc.doc_id })}
          />
        {/if}
        <Button
          label={t("journey.progress.open")}
          onclick={() => onopen?.({ kind: "progress" })}
        />
      </div>
    {:else}
      <EmptyState title={t("journey.progress.empty")}>
        {#snippet actions()}
          <Button label={t("journey.no_match.action")} onclick={resetFilter} />
        {/snippet}
      </EmptyState>
    {/if}
  {:else if tab === "output"}
    <OutputView
      lead={t("journey.output.lead", { scope: scopeName(data, filter.scope) })}
      request={outputRequest}
      read={readOutput}
      {today}
      onday={openDay}
      {onopen}
      onrestored={focusHeading}
    />
  {/if}
{/snippet}

<div class="page" class:embedded bind:this={root}>
  {#if embedded}
    {#if live}
      <div class="navigation end">{@render live.goalButton()}</div>
    {/if}
  {:else}
    <header>
      <div>
        <p class="crumb">
          {#if data.story_title || situation !== "loading"}
            {t("journey.crumb", { story: data.story_title })}
          {:else}&nbsp;{/if}
        </p>
        <h1 tabindex="-1" bind:this={heading}>{t("journey.title")}</h1>
      </div>
      <div class="navigation">
        {#if live}{@render live.goalButton()}{/if}
        <Button
          label={t(live ? "journey.return" : "journey.back")}
          onclick={onback}
        >
          {#snippet icon()}
            <svg viewBox="0 0 24 24"><path d="M19 12H5M11 6l-6 6 6 6" /></svg>
          {/snippet}
        </Button>
      </div>
    </header>
  {/if}
  <Tabs
    label={t("journey.views")}
    tabs={TABS.filter((id) => !live || id !== "progress").map((id) => ({
      id,
      label: t(`journey.tab.${id}`),
    }))}
    selected={tab}
    onselect={(id: string) => (tab = id as JourneyTab)}
  >
    {#snippet panel()}
      {#if situation === "off"}
        <p role="status">{t("loi.module.off")}</p>
        {#if live}
          <div class="off">
            <Button
              label={t("journey.off.toolset")}
              onclick={live.openToolset}
            />
          </div>
        {:else}
          <EmptyState
            title={t("journey.off.title")}
            description={t("journey.off.text")}
          >
            {#snippet actions()}
              <Button
                label={t("journey.off.action")}
                onclick={() => onopen?.({ kind: "tools" })}
              />
            {/snippet}
          </EmptyState>
        {/if}{/if}
      {#if live?.recordingOff}
        <div class="recording-off" role="status">
          <span>{t(`journey.recording_off.${live.recordingOff}`)}</span>
          <Button
            label={t("journey.recording_off.open")}
            onclick={live.openRecording}
          />
        </div>
      {/if}
      <div class="tools">
        <Dropdown
          label={t("journey.filter.scope")}
          options={scopes}
          value={filter.scope}
          disabled={waiting}
          onchange={setScope}
        />
        {#if hasPeriod}
          <div class="period">
            <span aria-hidden="true">{t("journey.filter.period")}</span>
            <SegmentedControl
              label={t("journey.filter.period")}
              options={periods}
              value={filter.period}
              onchange={(period: JourneyPeriodKey) => {
                if (filter.period !== period) live?.change(period);
                filter = { scope: filter.scope, period };
              }}
            />
          </div>
        {/if}
        {#if tab === "output" && scopeHasWiki(filter.scope)}
          <div class="period">
            <span aria-hidden="true">{t("journey.filter.content")}</span>
            <SegmentedControl
              label={t("journey.filter.content")}
              options={[
                {
                  value: "story",
                  label: t("journey.content.story"),
                  disabled: waiting,
                },
                {
                  value: "wiki",
                  label: t("journey.content.wiki"),
                  disabled: waiting,
                },
              ]}
              value={withWiki ? "wiki" : "story"}
              onchange={(value) => (withWiki = value === "wiki")}
            />
          </div>
        {/if}
      </div>
      <!-- Trong tab, Soạn thảo đã có dải «chỉ đọc» ở đầu trang (phiếu P-F79). -->
      {#if !(embedded && situation === "read_only")}
        <ViewStateNotice state={situation} onretry={retry} onreopen={retry} />
      {/if}
      {#if live?.failure}
        {@render live.failure()}
      {:else if situation === "loading"}
        <div aria-busy="true"><LoadingState /></div>
      {:else if readable || situation === "first"}
        {@render content()}
      {/if}
    {/snippet}
  </Tabs>
</div>

<style>
  /* A26 `.jm`: lề 20 px trên, 32 px hai bên, 30 px dưới. */
  .page {
    padding: var(--space-5) var(--space-6) var(--space-6);
    font-size: var(--font-size-body);
  }

  /* Trong tab: nút «Mục tiêu viết…» cùng hàng với các mục, sát mép phải (HD-421). Có câu lỗi thì về hàng riêng. */
  .embedded {
    position: relative;
    padding-block-start: var(--space-3);
  }

  .embedded .end:not(:has([role="alert"])) {
    position: absolute;
    inset-block-start: var(--space-3);
    inset-inline-end: var(--space-6);
    margin: 0;
  }

  .off {
    margin-block-end: var(--space-4);
  }

  .navigation {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-2);
  }

  .end {
    justify-content: flex-end;
    margin-block-end: var(--space-3);
  }

  header {
    display: flex;
    flex-wrap: wrap;
    align-items: flex-end;
    justify-content: space-between;
    gap: var(--space-3);
    margin-block-end: var(--space-3);
  }

  p {
    margin: var(--space-2) 0;
    color: var(--color-text-muted);
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
  }

  .crumb {
    margin: 0;
  }

  /* Tiêu đề 28 px của bản sao, xấp xỉ gấp đôi cỡ tiêu đề mục. */
  h1 {
    margin: 0;
    font-family: var(--font-writing);
    font-size: calc(var(--font-size-heading) * 2);
    font-weight: var(--font-weight-regular);
    line-height: 1.2;
  }

  h1:focus-visible {
    outline: var(--focus-ring-width) solid var(--color-focus);
    outline-offset: var(--focus-ring-width);
  }

  svg {
    display: block;
    inline-size: var(--space-4);
    block-size: var(--space-4);
    fill: none;
    stroke: currentColor;
    stroke-width: 1.8;
    stroke-linecap: round;
    stroke-linejoin: round;
  }

  .recording-off,
  .tools,
  .period,
  .only-day,
  .commands {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-2);
  }

  .tools {
    gap: var(--space-3);
    margin-block-end: var(--space-3);
  }

  .period,
  .only-day {
    color: var(--color-text-muted);
    font-size: var(--font-size-secondary);
  }

  .recording-off {
    margin-block-end: var(--space-3);
    color: var(--color-text-muted);
    font-size: var(--font-size-secondary);
  }

  .commands {
    margin-block: var(--space-3);
  }

  .page :global(.notice) {
    margin-block-end: var(--space-3);
  }

  @media (width < 840px) {
    .page {
      padding: var(--space-4);
    }

    .embedded {
      padding-block-start: var(--space-3);
    }

    .embedded .end:not(:has([role="alert"])) {
      inset-inline-end: var(--space-4);
    }
  }
</style>
