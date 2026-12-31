<!-- Danh sách Timeline của Thư viện (phiếu P-B71; A25 mục 3). -->
<script lang="ts">
  import { tick } from "svelte";
  import { t } from "../../i18n/translate";
  import type { ViewState } from "../../shell/view-state";
  import ViewStateNotice from "../../shell/ViewStateNotice.svelte";
  import Button from "../../ui/basic/Button.svelte";
  import EmptyState from "../../ui/basic/EmptyState.svelte";
  import LoadingState from "../../ui/basic/LoadingState.svelte";
  import NewTimelineDialog from "./NewTimelineDialog.svelte";
  import {
    canWrite,
    type StoryChoice,
    type TimelineItem,
    type TimelineWrite,
  } from "./scenes";

  interface Props {
    independentEnabled?: boolean;
    timelines: readonly TimelineItem[];
    stories: readonly StoryChoice[];
    situation: ViewState;
    // Trả false khi nơi dùng không mở màn khác: danh sách tô dòng đó thay cho việc mở.
    onopentimeline: (timelineId: string) => boolean;
    oncreate: (
      name: string,
      storyId: string | null,
      pending: TimelineWrite,
    ) => void | Promise<string | void>;
  }

  let {
    independentEnabled = true,
    timelines,
    stories,
    situation,
    onopentimeline,
    oncreate,
  }: Props = $props();

  let root = $state<HTMLElement>();
  let header = $state<HTMLElement>();
  let title = $state<HTMLElement>();
  let dialogOpen = $state(false);
  let current = $state<string | null>(null);

  const disabled = $derived(!canWrite(situation) || situation === "loading");

  function owner(timeline: TimelineItem): string {
    if (timeline.story_title !== undefined && timeline.story_id !== null)
      return timeline.story_title || t("library.story.untitled");
    const story = stories.find(
      ({ story_id }) => story_id === timeline.story_id,
    );
    return story?.title ?? t("scene_forms.timelines.independent");
  }

  async function open(timelineId: string): Promise<void> {
    dialogOpen = false;
    if (onopentimeline(timelineId)) return;
    current = timelineId;
    await focusAfterClose(() =>
      root?.querySelector<HTMLElement>("[aria-current]"),
    );
  }

  // Hộp vừa đóng còn trả focus về nút mở nó ở sự kiện `close`; chờ xong rồi mới đưa tới đích.
  async function focusAfterClose(
    target: () => HTMLElement | null | undefined,
  ): Promise<void> {
    await tick();
    const view = root?.ownerDocument.defaultView;
    view?.requestAnimationFrame(() => target()?.focus());
  }

  export function focusTitle(): void {
    title?.focus();
  }

  async function create(
    name: string,
    storyId: string | null,
    pending: TimelineWrite,
  ) {
    const first = timelines.length === 0;
    const id = await oncreate(name, storyId, pending);
    if (id) {
      await open(id);
      return;
    }
    dialogOpen = false;
    // Timeline đầu tiên làm trạng thái rỗng biến mất cùng nút đã mở hộp: focus sang nút ở đầu trang.
    if (first) void focusAfterClose(() => header?.querySelector("button"));
  }
</script>

<section bind:this={root}>
  <ViewStateNotice state={situation} />
  <header bind:this={header}>
    <h2 bind:this={title} tabindex="-1">
      {t("scene_forms.timelines.title")}
    </h2>
    {#if situation !== "off" && (timelines.length > 0 || situation === "loading")}
      {@render add()}
    {/if}
  </header>
  {#if situation === "off"}
    <p class="message" role="status">{t("loi.module.off")}</p>
  {:else if situation === "loading"}
    <LoadingState />
  {:else if timelines.length === 0}
    <EmptyState
      title={t("scene_forms.timelines.empty")}
      level={3}
      actions={add}
    />
  {:else}
    <ul>
      {#each timelines as timeline (timeline.timeline_id)}
        <li>
          <button
            type="button"
            class:fresh={timeline.fresh}
            aria-current={current === timeline.timeline_id ? "true" : undefined}
            data-timeline={timeline.timeline_id}
            onclick={() => void open(timeline.timeline_id)}
          >
            <span class="badge" aria-hidden="true">
              <svg viewBox="0 0 24 24">
                <path d="M4 6h10M4 12h16M4 18h7M17 4v4M11 10v4M14 16v4" />
              </svg>
            </span>
            <span class="name">
              <b>{timeline.name}</b>
              <small>
                {t(
                  timeline.story_id === null
                    ? "scene_forms.timelines.events"
                    : "scene_forms.timelines.scenes",
                  { count: timeline.count },
                )}
              </small>
            </span>
            <span class="owner">{owner(timeline)}</span>
          </button>
        </li>
      {/each}
    </ul>
  {/if}
</section>

{#snippet add()}
  <Button
    label={t("scene_forms.timelines.add")}
    {disabled}
    onclick={() => (dialogOpen = true)}
  />
{/snippet}

<NewTimelineDialog
  {independentEnabled}
  bind:open={dialogOpen}
  {timelines}
  {stories}
  onopentimeline={(id: string) => void open(id)}
  oncreate={create}
/>

<style>
  section {
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
  }

  header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-3);
  }

  h2 {
    margin: 0;
    font-size: var(--font-size-heading);
    font-weight: var(--font-weight-strong);
    line-height: var(--line-height-heading);
  }

  .message {
    margin: 0;
    color: var(--color-text-muted);
  }

  ul {
    display: flex;
    flex-direction: column;
    gap: calc(var(--space-1) + var(--space-1) / 2);
    margin: 0;
    padding: 0;
    list-style: none;
  }

  /* `.tli`: 34 px, phần tên, nhãn chủ. */
  button {
    box-sizing: border-box;
    display: grid;
    grid-template-columns:
      calc(var(--space-6) + var(--space-1) / 2) minmax(0, 1fr)
      minmax(0, auto);
    gap: var(--space-3);
    align-items: center;
    inline-size: 100%;
    padding: var(--space-2) var(--space-3);
    border: var(--border-width) solid var(--color-line);
    border-radius: var(--radius-control);
    background: var(--color-paper);
    color: inherit;
    font: inherit;
    text-align: start;
    cursor: pointer;
  }

  button:hover,
  .fresh,
  button[aria-current] {
    background: var(--color-selected);
  }

  .fresh,
  button[aria-current] {
    border-color: var(--color-accent);
  }

  button:focus-visible {
    outline: var(--focus-ring-width) solid var(--color-focus);
    outline-offset: var(--border-width);
  }

  .badge {
    display: grid;
    place-items: center;
    block-size: var(--space-6);
    border-radius: var(--radius-control);
    background: var(--color-selected);
  }

  svg {
    inline-size: var(--space-4);
    block-size: var(--space-4);
    fill: none;
    stroke: currentColor;
    stroke-width: 1.8;
    stroke-linecap: round;
    stroke-linejoin: round;
  }

  b,
  small {
    display: block;
    overflow-wrap: anywhere;
  }

  b {
    font-weight: var(--font-weight-strong);
  }

  small {
    color: var(--color-text-muted);
    font-size: var(--font-size-label);
    line-height: var(--line-height-label);
  }

  /* `.tg`: viên đặc không viền; nền pha từ màu chữ như `--line2` nên vẫn tách khi dòng đang tô. */
  .owner {
    padding: calc(var(--space-1) / 4) var(--space-2);
    border-radius: var(--radius-pill);
    background: color-mix(in srgb, var(--color-text) 9%, transparent);
    font-size: var(--font-size-label);
    line-height: var(--line-height-label);
    overflow-wrap: anywhere;
  }
</style>
