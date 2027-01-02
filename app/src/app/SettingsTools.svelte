<!-- Nhóm «Công cụ» của Cài đặt (phiếu P-F62, hàng 11): mặc định cho Truyện mới, hai công tắc của cả Thư viện, và lối vào
     Bộ công cụ của từng Truyện. -->
<script lang="ts">
  import { onMount, tick } from "svelte";
  import { appCommands } from "../lib/bridge/app-commands";
  import { PendingOp } from "../lib/bridge/pending-op";
  import { t } from "../lib/i18n/translate";
  import { showToast } from "../lib/shell/toast";
  import type { LibraryId } from "../lib/types/gen/LibraryId";
  import type { StoryId } from "../lib/types/gen/StoryId";
  import Button from "../lib/ui/basic/Button.svelte";
  import ErrorState from "../lib/ui/basic/ErrorState.svelte";
  import LoadingState from "../lib/ui/basic/LoadingState.svelte";
  import Switch from "../lib/ui/basic/Switch.svelte";
  import { toAppError } from "../lib/workspace/autosave";
  import { DEFAULT_SHELF_PAGE_SIZE } from "../lib/features/library/library-adapter";
  import { kitSummary } from "../lib/features/toolset/labels";
  import { kitAt, STORY_SCOPE } from "../lib/features/toolset/toolset";
  import SettingRow from "../lib/features/settings-general/SettingRow.svelte";

  interface Props {
    disabled: boolean;
    // Dòng cần đứng sẵn khi mở từ nơi khác: `journey`, `loose_drafts`.
    setting?: string;
  }

  let { disabled, setting }: Props = $props();

  const app = appCommands();
  const JOURNEY = "jour.goal";
  const LOOSE_DRAFTS = "lang.loose_drafts";
  const library = { kind: "library" } as const;

  interface StoryRow {
    readonly id: StoryId;
    readonly title: string;
    // `null` khi chưa đọc được Bộ công cụ của Truyện.
    readonly kit: string | null;
  }

  let root = $state<HTMLElement>();
  let libraryId = $state.raw<LibraryId | null>(null);
  let switches = $state.raw<{ journey: boolean; loose: boolean } | null>(null);
  let stories = $state.raw<readonly StoryRow[]>([]);
  let total = $state(0);
  let loaded = $state(false);
  let reading = $state(false);
  let error = $state.raw<unknown>(null);
  let busy = $state(false);
  let alive = true;
  const ops = new PendingOp();

  async function rowOf(id: StoryId, title: string): Promise<StoryRow> {
    const kit = await app
      .cfgToolsGet({ target: { kind: "story", id } })
      .then((tools) => kitSummary(kitAt(STORY_SCOPE, tools)))
      .catch(() => null);
    return { id, title: title || t("library.story.untitled"), kit };
  }

  // Một trang của Kệ mỗi lượt.
  async function readPage(): Promise<void> {
    if (reading) return;
    reading = true;
    error = null;
    try {
      const page = await app.libShelfList({
        title_filter: null,
        sort: null,
        offset: stories.length,
        limit: DEFAULT_SHELF_PAGE_SIZE,
      });
      const rows = await Promise.all(
        page.stories.map(({ story_id, title }) => rowOf(story_id, title)),
      );
      if (!alive) return;
      libraryId = page.library_id;
      total = page.total_stories;
      const known = new Set(stories.map(({ id }) => id));
      stories = [...stories, ...rows.filter(({ id }) => !known.has(id))];
      if (!loaded) await readSwitches();
      loaded = true;
    } catch (reason) {
      if (alive) error = reason;
    } finally {
      reading = false;
    }
  }

  async function readSwitches(): Promise<void> {
    if (libraryId === null) return;
    const { features, settings } = await app.cfgScopeGet({
      target: { kind: "library", id: libraryId },
    });
    if (!alive) return;
    switches = {
      journey: features[JOURNEY]?.value === true,
      loose: settings[LOOSE_DRAFTS]?.value === true,
    };
  }

  onMount(() => {
    void readPage().then(async () => {
      if (!alive || setting === undefined) return;
      await tick();
      const row = root?.querySelector<HTMLElement>(
        `[data-setting="${CSS.escape(setting)}"]`,
      );
      const target =
        row?.querySelector<HTMLElement>("[data-control] button:enabled") ??
        row?.querySelector<HTMLElement>("[data-label]");
      target?.focus();
      target?.scrollIntoView({ block: "nearest" });
    });
    return () => (alive = false);
  });

  async function write(
    key: string,
    send: (op_id: Parameters<Parameters<PendingOp["run"]>[1]>[0]) => unknown,
  ): Promise<void> {
    if (busy) return;
    busy = true;
    try {
      await ops.run(key, async (op_id) => {
        await send(op_id);
      });
    } catch (reason) {
      showToast({ message: t(`loi.${toAppError(reason).code}`) });
    } finally {
      // Lượt báo lỗi có thể đã tới kho.
      app.features.invalidate();
      await readSwitches().catch(() => undefined);
      busy = false;
    }
  }

  const setJourney = (on: boolean) =>
    write(`journey ${on}`, async (op_id) => {
      const { stamp } = await app.cfgToolsGet({ target: library });
      await app.cfgToolsChange({
        op_id,
        target: library,
        stamp,
        action: {
          kind: "apply",
          edit: { kind: "switch", module: "m08_journey", on },
        },
      });
    });

  const setLoose = (value: boolean) =>
    write(`loose ${value}`, (op_id) =>
      libraryId === null
        ? undefined
        : app.cfgScopeSet({
            op_id,
            target: { kind: "library", id: libraryId },
            key: LOOSE_DRAFTS,
            value,
          }),
    );

  const storyHref = (id: StoryId) =>
    `#/p/toolset?${new URLSearchParams({ story: id }).toString()}`;
  const locked = $derived(disabled || busy);
</script>

<div bind:this={root} aria-busy={!loaded && error === null}>
  <p class="lead">{t("settings_general.tools.lead")}</p>
  {#if error !== null}
    <ErrorState {error} onretry={() => void readPage()} />
  {/if}
  {#if !loaded}
    {#if error === null}<LoadingState />{/if}
  {:else}
    <section class="block">
      <SettingRow
        id="new_story"
        label={t("settings_general.tools.new_story")}
        description={t("settings_general.tools.new_story.description")}
      >
        <a class="open" href="#/p/toolset?scope=new-story">
          {t("settings_general.tools.new_story.open")}
        </a>
      </SettingRow>
      {#if switches}
        <SettingRow
          id="journey"
          label={t("settings_general.tools.journey")}
          description={t("settings_general.tools.journey.description")}
        >
          <Switch
            label={t("settings_general.tools.journey")}
            hideLabel
            disabled={locked}
            bind:checked={
              () => switches?.journey ?? false, (on) => void setJourney(on)
            }
          />
        </SettingRow>
        <SettingRow
          id="loose_drafts"
          label={t("settings_general.tools.loose_drafts")}
          description={t("settings_general.tools.loose_drafts.description")}
        >
          <Switch
            label={t("settings_general.tools.loose_drafts")}
            hideLabel
            disabled={locked}
            bind:checked={
              () => switches?.loose ?? false, (on) => void setLoose(on)
            }
          />
        </SettingRow>
      {/if}
    </section>
    {#if stories.length > 0}
      <section class="block">
        <h3>{t("settings_general.tools.stories")}</h3>
        <ul aria-label={t("settings_general.tools.stories")}>
          {#each stories as story (story.id)}
            <li>
              <a href={storyHref(story.id)}>{story.title}</a>
              {#if story.kit}<small>{story.kit}</small>{/if}
            </li>
          {/each}
        </ul>
        {#if stories.length < total}
          <Button
            label={t("settings_general.tools.more")}
            busy={reading}
            onclick={() => void readPage()}
          />
        {/if}
      </section>
    {/if}
  {/if}
</div>

<style>
  .lead {
    margin: var(--space-2) 0 0;
    color: var(--color-text-muted);
  }

  ul {
    margin: 0 0 var(--space-3);
    padding: 0;
    list-style: none;
  }

  li {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: 0 var(--space-4);
    min-block-size: var(--control-height);
    padding: var(--space-2) 0 var(--space-2) var(--space-3);
    border-block-end: var(--border-width) solid var(--color-line);
    overflow-wrap: anywhere;
  }

  small {
    color: var(--color-text-muted);
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
  }

  a {
    color: var(--color-accent);
  }

  a:focus-visible {
    border-radius: var(--radius-control);
    outline: var(--focus-ring-width) solid var(--color-focus);
    outline-offset: var(--focus-ring-width);
  }
</style>
