<!-- Hồ sơ Wiki đang được dùng: đổi tên, gộp, lưu trữ (phiếu P-B67; A20 mục 2). Màn chỉ nhận dữ liệu và hàm xử lý
     qua props; phiếu nối lệnh thay nguồn, không sửa màn. -->
<script lang="ts">
  import { onMount, tick } from "svelte";
  import { t } from "../../i18n/translate";
  import { showToast } from "../../shell/toast";
  import type { ViewState } from "../../shell/view-state";
  import ViewStateNotice from "../../shell/ViewStateNotice.svelte";
  import Button from "../../ui/basic/Button.svelte";
  import EmptyState from "../../ui/basic/EmptyState.svelte";
  import MenuButton from "../../ui/overlay/MenuButton.svelte";
  import ArchiveDialog from "./ArchiveDialog.svelte";
  import Band from "./Band.svelte";
  import { aliasList } from "./labels";
  import MergeDialog from "./MergeDialog.svelte";
  import { usagePlaceGroups } from "./place-groups";
  import PlaceGroups from "./PlaceGroups.svelte";
  import RenameDialog from "./RenameDialog.svelte";
  import {
    countPlaces,
    type ArchiveRequest,
    type CommandOutcome,
    type DoneOutcome,
    type MergeRequest,
    type RenameRequest,
    type UsageKind,
    type UsagePreview,
    type UsageProfile,
  } from "./usage";

  type Command = "rename" | "merge" | "icon" | "archive";

  interface Props {
    profile: UsageProfile;
    preview: UsagePreview;
    situation: ViewState;
    // Một hộp vừa mở và đang cho xem chỗ dùng.
    onpreview: () => void;
    onrename: (request: RenameRequest) => Promise<CommandOutcome>;
    onmerge: (request: MergeRequest) => Promise<CommandOutcome>;
    onarchive: (request: ArchiveRequest) => Promise<CommandOutcome>;
    onicon: () => void;
    onviewarchive: () => void;
    ontoolkit: () => void;
    onretry: () => void;
  }

  let {
    profile,
    preview,
    situation,
    onpreview,
    onrename,
    onmerge,
    onarchive,
    onicon,
    onviewarchive,
    ontoolkit,
    onretry,
  }: Props = $props();

  const id = $props.id();
  let box = $state<Exclude<Command, "icon"> | null>(null);
  // Nhóm có chỗ đã sửa làm lượt Hoàn tác gộp bị từ chối.
  let conflict = $state<UsageKind | null>(null);
  let heading = $state<HTMLHeadingElement>();
  let groups = $state<{ reveal: (key: string) => void }>();

  const readOnly = $derived(situation === "read_only");
  const used = $derived(preview.usage ? countPlaces(preview.usage) : null);
  const aliases = $derived(aliasList(profile.aliases));
  const items = $derived([
    { id: "rename", label: t("wiki_usage.command.rename"), disabled: readOnly },
    {
      id: "merge",
      label: t("wiki_usage.command.merge"),
      disabled: readOnly || preview.candidates.length === 0,
    },
    { id: "icon", label: t("wiki_usage.command.icon"), disabled: readOnly },
    {
      id: "archive",
      label: t("wiki_usage.command.archive"),
      disabled: readOnly || profile.archived,
      separatorBefore: true,
    },
  ]);

  // Màn bị gỡ khi thông báo còn hiện: Hoàn tác vẫn chạy, chỉ không còn chỗ để hiện dải báo.
  let mounted = true;
  onMount(() => () => (mounted = false));

  async function run(command: Command): Promise<void> {
    conflict = null;
    if (command === "icon") {
      onicon();
    } else if (command === "archive" && used === 0) {
      const outcome = await onarchive({ expected_rev: preview.rev });
      if (outcome.kind === "done") archived(outcome);
    } else {
      box = command;
      await tick();
      onpreview();
    }
  }

  function announce(
    outcome: DoneOutcome,
    message: string,
    undone: string,
    onview?: () => void,
  ): void {
    const undo = async () => {
      const result = await outcome.undo();
      if (result.kind === "done") showToast({ message: undone });
      else if (mounted) conflict = result.changed;
    };
    showToast({
      message,
      onundo: () => void undo(),
      ...(onview ? { onview } : {}),
    });
  }

  function renamed(
    outcome: DoneOutcome,
    change: { old: string; new: string; replaced: number },
  ): void {
    const suffix = change.replaced > 0 ? "_replaced" : "";
    const values = { old: change.old, new: change.new, count: change.replaced };
    announce(
      outcome,
      t(`wiki_usage.toast.renamed${suffix}`, values),
      t(`wiki_usage.toast.rename_undone${suffix}`, values),
    );
  }

  function merged(outcome: DoneOutcome, name: string): void {
    heading?.focus();
    announce(
      outcome,
      t("wiki_usage.toast.merged", { name, kept: profile.title }),
      t("wiki_usage.toast.merge_undone", { name }),
    );
  }

  function archived(outcome: DoneOutcome): void {
    const name = profile.title;
    announce(
      outcome,
      t("wiki_usage.toast.archived", { name }),
      t("wiki_usage.toast.archive_undone", { name }),
      onviewarchive,
    );
  }

  function showChanged(): void {
    if (conflict) groups?.reveal(conflict);
    conflict = null;
  }
</script>

<div class="page">
  {#if situation === "off"}
    <EmptyState
      title={t("wiki_usage.off.title")}
      description={t("wiki_usage.off.text")}
    >
      {#snippet actions()}
        <Button label={t("wiki_usage.off.toolkit")} onclick={ontoolkit} />
      {/snippet}
    </EmptyState>
  {:else if situation === "locked"}
    <ViewStateNotice state={situation} onreopen={onretry} />
  {:else}
    <p class="crumb">
      {t("wiki_usage.crumb.page", { story: profile.story_title })}
    </p>
    {#if profile.archived}
      <Band
        tone="warn"
        message={used
          ? t("wiki_usage.archived_used", { count: used })
          : t("wiki_usage.archived")}
        action={t("wiki_usage.view_archive")}
        onaction={onviewarchive}
      />
    {/if}
    <header>
      <span class="avatar" aria-hidden="true">
        <svg viewBox="0 0 24 24">
          <path
            d="M12 12a3.5 3.5 0 1 0 0-7 3.5 3.5 0 0 0 0 7ZM5 20a7 7 0 0 1 14 0"
          />
        </svg>
      </span>
      <div class="name">
        <h1 bind:this={heading} tabindex="-1">{profile.title}</h1>
        <p>
          {t(aliases ? "wiki_usage.subtitle_aliases" : "wiki_usage.subtitle", {
            type: profile.type_name,
            story: profile.story_title,
            aliases,
          })}
        </p>
      </div>
      <Button
        label={t("wiki_usage.command.rename")}
        disabled={readOnly}
        onclick={() => void run("rename")}
      >
        {#snippet icon()}
          <svg viewBox="0 0 24 24">
            <path d="m4 20 5-1 11-11-4-4L5 15l-1 5ZM14 6l4 4" />
          </svg>
        {/snippet}
      </Button>
      <MenuButton
        {items}
        label={t("wiki_usage.command.more")}
        onselect={(command: string) => void run(command as Command)}
      >
        <svg class="dots" viewBox="0 0 24 24" aria-hidden="true">
          <path d="M6 12h.01M12 12h.01M18 12h.01" />
        </svg>
      </MenuButton>
    </header>
    <ViewStateNotice state={situation} {onretry} />
    {#if conflict}
      <Band
        tone="error"
        message={t("wiki_usage.undo_conflict")}
        action={t("wiki_usage.view_changed")}
        onaction={showChanged}
      />
    {/if}
    <div class="cards">
      <section aria-labelledby={`${id}-overview`}>
        <h2 id={`${id}-overview`}>{t("wiki_usage.card.overview")}</h2>
        <p>{profile.summary}</p>
      </section>
      <section aria-labelledby={`${id}-usage`}>
        <h2 id={`${id}-usage`}>{t("wiki_usage.card.usage")}</h2>
        {#if preview.usage === null}
          <p role="status">{t("wiki_usage.checking")}</p>
        {:else if used === 0}
          <p>{t("wiki_usage.unused")}</p>
        {:else}
          <PlaceGroups
            bind:this={groups}
            groups={usagePlaceGroups(preview.usage)}
          />
        {/if}
      </section>
      <section aria-labelledby={`${id}-names`}>
        <h2 id={`${id}-names`}>{t("wiki_usage.card.names")}</h2>
        <p>
          {t(aliases ? "wiki_usage.names" : "wiki_usage.names_none", {
            name: profile.title,
            aliases,
          })}
        </p>
      </section>
    </div>
  {/if}
</div>

{#if box === "rename"}
  <RenameDialog
    {profile}
    {preview}
    {onrename}
    {onretry}
    onclosed={() => (box = null)}
    ondone={renamed}
  />
{:else if box === "merge"}
  <MergeDialog
    {profile}
    {preview}
    {onmerge}
    {onretry}
    onclosed={() => (box = null)}
    ondone={merged}
  />
{:else if box === "archive"}
  <ArchiveDialog
    {profile}
    {preview}
    {onarchive}
    {onretry}
    onclosed={() => (box = null)}
    ondone={archived}
  />
{/if}

<style>
  /* A20 `.main.wp`: lề 22 × 32 px, đáy 40 px. */
  .page {
    display: flex;
    flex-direction: column;
    gap: var(--space-4);
    padding: var(--space-5) var(--space-6) var(--space-7);
  }

  p {
    margin: 0;
    overflow-wrap: anywhere;
  }

  .crumb,
  .name p {
    color: var(--color-text-muted);
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
  }

  header {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-3);
  }

  /* Ô hình 52 px (48 + 4). */
  .avatar {
    display: grid;
    flex: none;
    place-items: center;
    inline-size: calc(var(--space-7) + var(--space-1));
    block-size: calc(var(--space-7) + var(--space-1));
    border-radius: var(--radius-panel);
    background: var(--color-selected);
    color: var(--color-accent);
  }

  .name {
    flex: 1;
    min-inline-size: 0;
  }

  /* Tiêu đề 30 px của bản sao, gấp đôi cỡ tiêu đề mục. */
  h1 {
    margin: 0;
    font-size: calc(var(--font-size-heading) * 2);
    font-weight: var(--font-weight-strong);
    line-height: 1.2;
    overflow-wrap: anywhere;
  }

  h1:focus-visible {
    outline: var(--focus-ring-width) solid var(--color-focus);
    outline-offset: var(--focus-ring-width);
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

  .dots {
    stroke-width: 3;
  }

  .avatar svg {
    inline-size: var(--space-5);
    block-size: var(--space-5);
  }

  .cards {
    display: grid;
    grid-template-columns: 1.2fr 1fr 1fr;
    align-items: start;
    gap: var(--space-3);
  }

  section {
    min-inline-size: 0;
    padding: var(--space-3) var(--space-4);
    border: var(--border-width) solid var(--color-line);
    border-radius: var(--radius-control);
    background: var(--color-paper);
  }

  h2 {
    margin: 0 0 var(--space-2);
    font-size: var(--font-size-body);
    font-weight: var(--font-weight-strong);
    line-height: var(--line-height-body);
  }

  section p {
    color: var(--color-text-muted);
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-body);
  }

  @media (width < 840px) {
    .cards {
      grid-template-columns: minmax(0, 1fr);
    }
  }
</style>
