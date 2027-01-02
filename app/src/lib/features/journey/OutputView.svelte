<!-- Mục Sản lượng (phiếu P-B72, P-E34; A26 `.kp`, `.bars`): tự đọc số của kỳ, nên đang tải và lỗi không ảnh hưởng mục
     khác. 0, «Chưa đo», «Đo một phần» và ngày chưa tới là bốn nghĩa khác nhau. -->
<script lang="ts">
  import { tick, untrack } from "svelte";
  import { t } from "../../i18n/translate";
  import type { JourOutputDay } from "../../types/gen/JourOutputDay";
  import type { JourOutputGetRes } from "../../types/gen/JourOutputGetRes";
  import Button from "../../ui/basic/Button.svelte";
  import LoadingState from "../../ui/basic/LoadingState.svelte";
  import { activeGap } from "../../workspace/active-gap.svelte";
  import {
    scopeHasWiki,
    unmeasuredRanges,
    type JourneyLink,
    type OutputRequest,
    type ReadOutput,
  } from "./journey";
  import {
    activeTimeText,
    dayLabel,
    formatNumber,
    rangeLabel,
    wikiShare,
  } from "./labels";
  import Stats from "./Stats.svelte";

  interface Props {
    lead: string;
    request: OutputRequest;
    read: ReadOutput;
    today: string;
    onday: (day: JourOutputDay) => void;
    // Chỉ màn mẫu có nơi mở tùy chọn nhật ký.
    onopen?: (link: JourneyLink) => void;
    // Đọc lại được sau lỗi, nút «Thử lại» đã biến mất.
    onrestored: () => void;
  }

  let { lead, request, read, today, onday, onopen, onrestored }: Props =
    $props();

  const id = $props.id();
  let expanded = $state(false);
  let output = $state.raw<JourOutputGetRes>();
  let failed = $state(false);
  let failure = $state<HTMLDivElement>();
  // Chỉ lượt đọc mới nhất được hiện.
  let turn = 0;

  const most = $derived(
    Math.max(1, ...(output?.days ?? []).map((item) => item.amounts.words ?? 0)),
  );
  const gaps = $derived(
    unmeasuredRanges(output?.days ?? [])
      .map((range) => rangeLabel(range, today))
      .join(", "),
  );
  const share = $derived(output ? wikiShare(output.total) : null);

  async function load(wanted: OutputRequest): Promise<void> {
    const own = ++turn;
    failed = false;
    output = undefined;
    try {
      const result = await read(wanted);
      if (own === turn) output = result;
    } catch {
      if (own === turn) failed = true;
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
    const page = globalThis.document;
    // Tác giả đã sang chỗ khác trong lúc đọc thì không kéo tiêu điểm về.
    if (page.activeElement !== page.body) return;
    if (failed) failure?.querySelector("button")?.focus();
    else if (output) onrestored();
  }

  const stat = (value: number | null, missing: string) =>
    value === null
      ? { value: missing, missing: true }
      : { value: formatNumber(Math.round(value)) };
</script>

<p>{lead}</p>
{#if failed}
  <div class="failure" bind:this={failure}>
    <p role="alert">{t("journey.output.failure")}</p>
    <Button label={t("journey.retry")} onclick={() => void retry()} />
  </div>
{:else if !output}
  <LoadingState />
{:else}
  <Stats
    items={[
      {
        ...stat(output.total.words, t("journey.unmeasured")),
        label: t("journey.output.words"),
      },
      {
        ...stat(output.total.minutes, t("journey.no_data")),
        label: t("journey.output.minutes"),
      },
      {
        ...stat(output.total.sessions, t("journey.unmeasured")),
        label: t("journey.output.sessions"),
      },
    ]}
  />
  {#if share}<p>{share}</p>{/if}
  {#if output.total.drafts_untimed}
    <p>{t("journey.output.drafts_untimed")}</p>
  {/if}
  <ul aria-label={t("journey.output.days")}>
    {#each output.days as item (item.day)}
      {@const words = item.amounts.words}
      <li>
        <button
          type="button"
          class="day"
          class:gap={item.status === "unmeasured"}
          onclick={() => onday(item)}
        >
          <span>{dayLabel(item.day, today)}</span>
          {#if item.status === "upcoming"}
            <span></span>
            <span></span>
          {:else}
            <span
              class="bar"
              aria-hidden="true"
              style:inline-size={`${Math.max(1, ((words ?? most) / most) * 100)}%`}
            ></span>
            <span class="amount">
              <b>
                {words === null
                  ? t("journey.unmeasured")
                  : t("journey.words", { count: formatNumber(words) })}
              </b>
              {#if item.status === "partially_measured"}
                <small>{t("journey.output.partial")}</small>
              {/if}
            </span>
          {/if}
        </button>
      </li>
    {/each}
  </ul>
  <p>
    {#if gaps}{t("journey.output.gap", { days: gaps })}{/if}
    {t("journey.output.measured_only")}
  </p>
  <button
    type="button"
    class="toggle"
    aria-expanded={expanded}
    aria-controls={`${id}-help`}
    onclick={() => (expanded = !expanded)}
  >
    <span class="chevron" aria-hidden="true"></span>
    {t("journey.output.help")}
  </button>
  <div id={`${id}-help`} hidden={!expanded}>
    <p>
      {#if output.total.sessions !== null}
        {t("journey.output.help_habit", {
          count: formatNumber(output.total.sessions),
        })}
      {/if}
      {t("journey.output.help_text")}
      {activeTimeText(activeGap())}
      {t("journey.active_time.earlier")}
    </p>
    <p>{t("journey.output.help_sessions")}</p>
    {#if scopeHasWiki(request.scope)}
      <p>
        {t("journey.output.help_wiki")}
        {#if request.scope === "story"}
          {t("journey.output.help_shared")}
        {/if}
      </p>
    {/if}
  </div>
{/if}
{#if onopen}
  <div class="commands">
    <Button
      label={t("journey.output.log_options")}
      onclick={() => onopen({ kind: "log_options" })}
    />
  </div>
{/if}

<style>
  p {
    margin: var(--space-2) 0;
    color: var(--color-text-muted);
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
  }

  /* A26 `.bars`: rộng nhất 560 px; `.br2`: ngày 70 px, số 90 px. */
  ul {
    display: flex;
    flex-direction: column;
    max-inline-size: calc(var(--space-8) * 8 - var(--space-4));
    margin: var(--space-4) 0 var(--space-2);
    padding: 0;
    list-style: none;
  }

  .day {
    display: grid;
    grid-template-columns: var(--space-8) minmax(0, 1fr) calc(
        var(--space-8) + var(--space-4)
      );
    align-items: center;
    gap: var(--space-3);
    inline-size: 100%;
    min-block-size: var(--control-height);
    padding: 0;
    border: 0;
    border-radius: var(--space-1);
    background: none;
    color: var(--color-text);
    font: inherit;
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
    text-align: start;
    cursor: pointer;
  }

  .day:hover {
    background: var(--color-selected);
  }

  .bar {
    box-sizing: border-box;
    block-size: var(--space-3);
    border-radius: var(--space-1);
    background: var(--color-accent);
  }

  .gap .bar {
    border: var(--border-width) dashed var(--color-text-muted);
    background: repeating-linear-gradient(
      45deg,
      var(--color-line) 0 var(--space-1),
      transparent var(--space-1) var(--space-2)
    );
  }

  .amount {
    text-align: end;
  }

  b {
    display: block;
    font-weight: var(--font-weight-medium);
    font-variant-numeric: tabular-nums;
  }

  small {
    display: block;
    color: var(--color-text-muted);
    font-size: var(--font-size-label);
    line-height: var(--line-height-label);
  }

  .gap b {
    color: var(--color-text-muted);
  }

  .toggle {
    display: inline-flex;
    align-items: center;
    gap: var(--space-2);
    min-block-size: var(--control-height);
    padding: 0;
    border: 0;
    background: none;
    color: var(--color-text);
    font: inherit;
    font-weight: var(--font-weight-strong);
    cursor: pointer;
  }

  .day:focus-visible,
  .toggle:focus-visible {
    outline: var(--focus-ring-width) solid var(--color-focus);
    outline-offset: var(--focus-ring-width);
  }

  .chevron {
    inline-size: var(--space-2);
    block-size: var(--space-2);
    border-block-end: 1.5px solid currentColor;
    border-inline-end: 1.5px solid currentColor;
    transform: rotate(-45deg);
  }

  .toggle[aria-expanded="true"] .chevron {
    transform: rotate(45deg);
  }

  .commands {
    margin-block-start: var(--space-3);
  }

  @media (forced-colors: active) {
    .bar {
      background: CanvasText;
    }
  }
</style>
