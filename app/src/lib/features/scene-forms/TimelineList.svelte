<!-- Danh sách Timeline của Thư viện (phiếu P-B71, P-F73; A25 mục 3): khung «Danh sách và trang đọc» với hai nhóm
     Thuộc Truyện, Độc lập; trang đọc hiện vài mục cuối. -->
<script lang="ts">
  import { tick } from "svelte";
  import { t } from "../../i18n/translate";
  import type { ViewState } from "../../shell/view-state";
  import ToolOffNotice from "../../shell/ToolOffNotice.svelte";
  import ViewStateNotice from "../../shell/ViewStateNotice.svelte";
  import Button from "../../ui/basic/Button.svelte";
  import EmptyState from "../../ui/basic/EmptyState.svelte";
  import type { ListGroup } from "../../ui/list-reader/layout";
  import ListReader from "../../ui/list-reader/ListReader.svelte";
  import type { LastScene } from "./last-scenes";
  import NewTimelineDialog from "./NewTimelineDialog.svelte";
  import {
    canWrite,
    type StoryChoice,
    type TimelineItem,
    type TimelineWrite,
  } from "./scenes";

  interface Props {
    // Khóa của phần nhớ mục chọn, nhóm gập, chỗ cuộn.
    view: string;
    independentEnabled?: boolean;
    timelines: readonly TimelineItem[];
    stories: readonly StoryChoice[];
    situation: ViewState;
    error?: unknown;
    onretry?: () => void;
    onopentimeline: (timelineId: string) => void;
    oncreate: (
      name: string,
      storyId: string | null,
      pending: TimelineWrite,
    ) => void | Promise<string | void>;
    // Vài mục cuối: cảnh của Truyện, hoặc sự kiện của Timeline độc lập.
    readscenes: (
      timeline: TimelineItem,
    ) => readonly LastScene[] | Promise<readonly LastScene[]>;
  }

  let {
    view,
    independentEnabled = true,
    timelines,
    stories,
    situation,
    error,
    onretry,
    onopentimeline,
    oncreate,
    readscenes,
  }: Props = $props();

  // `.ls-r`: 38 px.
  const ROW_HEIGHT = 38;

  type Entry = TimelineItem & { readonly id: string };

  let title = $state<HTMLElement>();
  let dialogOpen = $state(false);
  let selected = $state.raw<readonly string[]>([]);

  const disabled = $derived(!canWrite(situation) || situation === "loading");
  const groups = $derived.by((): readonly ListGroup<Entry>[] => {
    const entries = timelines.map((timeline) => ({
      ...timeline,
      id: timeline.timeline_id,
    }));
    return [
      {
        id: "story",
        label: t("scene_forms.timelines.new.scope_story"),
        items: entries.filter(({ story_id }) => story_id !== null),
      },
      {
        id: "independent",
        label: t("scene_forms.timelines.independent"),
        items: entries.filter(({ story_id }) => story_id === null),
      },
    ];
  });

  const rowOf = ({ name, story_id, count }: Entry) => ({
    name,
    fact: t(
      story_id === null
        ? "scene_forms.timelines.event_count"
        : "scene_forms.timelines.scene_count",
      { count },
    ),
  });

  function about(timeline: TimelineItem): string {
    const { story_id, story_title, count } = timeline;
    if (story_id === null) return t("scene_forms.timelines.events", { count });
    const story =
      story_title ??
      stories.find((choice) => choice.story_id === story_id)?.title;
    return t("scene_forms.timelines.scenes", {
      story: story || t("library.story.untitled"),
      count,
    });
  }

  const readScenes = async (timeline: Entry) =>
    timeline.count === 0 ? [] : await readscenes(timeline);

  async function open(timelineId: string): Promise<void> {
    dialogOpen = false;
    // Quay lại thì đứng đúng Timeline vừa mở, kể cả khi mở từ hộp «Timeline mới».
    selected = [timelineId];
    await tick();
    onopentimeline(timelineId);
  }

  export function focusTitle(): void {
    title?.focus();
  }

  async function create(
    name: string,
    storyId: string | null,
    pending: TimelineWrite,
  ) {
    const id = await oncreate(name, storyId, pending);
    if (id) await open(id);
    else dialogOpen = false;
  }
</script>

<section>
  <ViewStateNotice state={situation} />
  <h2 bind:this={title} tabindex="-1">
    {t("scene_forms.timelines.title")}
  </h2>
  {#if situation === "off"}
    <ToolOffNotice off={{ module: "m04_tl", story: null }} />
  {:else}
    <ListReader
      {view}
      label={t("scene_forms.timelines.title")}
      {groups}
      row={rowOf}
      rowHeight={ROW_HEIGHT}
      bind:selected
      onprimary={({ id }: Entry) => void open(id)}
      loading={situation === "loading"}
      {error}
      {onretry}
      load={readScenes}
      title={({ name }: Entry) => name}
    >
      {#snippet tools()}
        <b class="all">{t("scene_forms.timelines.all")}</b>
        <Button
          label={t("scene_forms.timelines.add")}
          {disabled}
          onclick={() => (dialogOpen = true)}
        />
      {/snippet}
      {#snippet empty()}
        <EmptyState
          title={t("scene_forms.timelines.empty")}
          description={t("scene_forms.timelines.empty_hint")}
          level={3}
        />
      {/snippet}
      {#snippet readerHead(timeline: Entry)}
        <span class="about">{about(timeline)}</span>
        <Button
          label={t("scene_forms.timelines.new.open")}
          variant="primary"
          onclick={() => void open(timeline.id)}
        />
      {/snippet}
      {#snippet reader(timeline: Entry, scenes: readonly LastScene[])}
        {#if timeline.count === 0}
          <p class="message">{t("scene_forms.timelines.blank")}</p>
        {:else if scenes.length > 0}
          {@const isStory = timeline.story_id !== null}
          <h4>
            {t(
              isStory
                ? "scene_forms.timelines.last_scenes"
                : "scene_forms.timelines.last_events",
            )}
          </h4>
          <ol class:numbered={isStory}>
            {#each scenes as scene (scene.scene_id)}
              <li data-last-scene>
                {#if isStory}
                  <span class="number">
                    {scene.number ?? t("scene_forms.timelines.planned")}
                  </span>
                {/if}
                <span class="scene">
                  {scene.title}
                </span>
              </li>
            {/each}
          </ol>
        {/if}
      {/snippet}
    </ListReader>
  {/if}
</section>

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

  h2 {
    margin: 0;
    font-size: var(--font-size-heading);
    font-weight: var(--font-weight-strong);
    line-height: var(--line-height-heading);
  }

  .all {
    font-weight: var(--font-weight-strong);
  }

  .message {
    margin: 0;
    color: var(--color-text-muted);
  }

  .about {
    flex: 1;
    min-inline-size: 0;
    overflow-wrap: anywhere;
  }

  h4 {
    margin: 0 0 var(--space-2);
    color: var(--color-text-muted);
    font-size: var(--font-size-label);
    font-weight: var(--font-weight-strong);
    line-height: var(--line-height-label);
  }

  ol {
    margin: 0;
    padding: 0;
    border-block-start: var(--border-width) solid var(--color-line);
    list-style: none;
  }

  li {
    padding-block: var(--space-2);
    border-block-end: var(--border-width) solid var(--color-line);
  }

  /* `.ls-f`: nhãn 130 px, bên phải là tên cảnh. */
  .numbered li {
    display: grid;
    grid-template-columns: calc(var(--space-6) * 4) minmax(0, 1fr);
    gap: var(--space-3);
  }

  .number {
    color: var(--color-text-muted);
    font-variant-numeric: tabular-nums;
  }

  .scene {
    overflow-wrap: anywhere;
  }
</style>
