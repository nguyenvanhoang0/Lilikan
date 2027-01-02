<script lang="ts">
  import { untrack } from "svelte";
  import { appCommands } from "../../bridge/app-commands";
  import { isAppError } from "../../bridge/gen/commands";
  import { PendingOp } from "../../bridge/pending-op";
  import { tagKey } from "../../bridge/tag-key";
  import { t } from "../../i18n/translate";
  import type { FeatureViewProps } from "../../shell/registry";
  import type { StoryId } from "../../types/gen/StoryId";
  import type { MenuItem } from "../../ui/overlay/menu";
  import ArchiveDialog from "./ArchiveDialog.svelte";
  import { newState } from "./browse-state";
  import LanguageNames from "./LanguageNames.svelte";
  import { ProfileMerger } from "./merge";
  import MergeDialog from "./MergeDialog.svelte";
  import MergeLog from "./MergeLog.svelte";
  import NamesDialog from "./NamesDialog.svelte";
  import { ProfileWriter } from "./profile-writer";
  import ProfileScope from "./ProfileScope.svelte";
  import ProfileSources from "./ProfileSources.svelte";
  import ProfileTags from "./ProfileTags.svelte";
  import RenameDialog from "./RenameDialog.svelte";
  import StoryActions from "./StoryActions.svelte";
  import type { TagActions } from "./tag-actions";
  import TagDialog from "./TagDialog.svelte";
  import TypesDialog from "./TypesDialog.svelte";
  import WikiProfile from "./WikiProfile.svelte";
  import {
    errorText,
    isWikiOff,
    pageOf,
    editHref as editHrefOf,
    profileHref,
    readProfile,
    replaceWithProfile,
    scopeOf,
    session,
    type ReadProfile,
  } from "./live";

  // Khi màn này nằm ở khung bên của Soạn thảo (phiếu P-F15): chỉ đọc, bấm liên kết không đổi trang.
  interface Beside {
    // Truyện đang viết; `null` khi bài ở Thư viện hoặc chưa biết.
    readonly story: StoryId | null;
    readonly onopenprofile: (id: string, title: string) => void;
    readonly oncompose: () => void;
    // Tên hiện hành của hồ sơ, cho đầu khung và tên tab.
    readonly onnamed: (title: string) => void;
  }

  let { params, onback, beside }: FeatureViewProps & { beside?: Beside } =
    $props();
  const commands = appCommands();
  const id = $derived(params.get("id"));
  let read = $state.raw<ReadProfile>();
  let loading = $state(true);
  let error = $state.raw<unknown>();
  let attempt = $state(0);
  let wikiOff = $state(false);
  // Truyện đã bật Dữ kiện theo mốc; chưa đọc được cờ thì coi là chưa.
  let timed = $state(false);
  // Truyện đã bật Thuật ngữ bản dịch; chưa đọc được cờ thì để bảng thuật ngữ trả lời.
  let termsOn = $state(false);
  // Liên kết vừa bấm ở khung bên biến mất cùng hồ sơ cũ nên tiêu đề mới nhận focus. Khung mới mở thì focus vẫn ở bài.
  let followed = $state(false);
  let dialog = $state<"rename" | "names" | "types" | "merge" | "archive">();
  // Tên cũ cần thay chữ khi hộp đổi tên mở từ «Thay chữ…» của thông báo (phiếu P-F21).
  let replacing = $state<string>();
  let screen = $state<{ focusHeading(): void }>();
  let naming = $state(false);
  let knownTags = $state.raw<readonly string[]>([]);
  let stories = $state<{ open(mode: "share" | "copy"): void }>();
  const retry = () => attempt++;
  const request = $derived({ id, attempt });
  const page = $derived(read && pageOf(read.profile, read.storyTitle));
  // Ghi theo ID lõi trả, không theo ID ở địa chỉ.
  const writer = $derived(read && new ProfileWriter(commands, read.profile));
  const merger = $derived(read && new ProfileMerger(commands, read.profile));

  const story = $derived(beside?.story ?? null);
  // Hồ sơ Dùng chung đọc cạnh bài thì theo Truyện đang viết, mở thành trang thì theo Thư viện.
  async function readFeatures(
    { profile: { scope_id, shared } }: ReadProfile,
    valid: () => boolean,
  ) {
    const target =
      shared && story !== null
        ? scopeOf(story, false)
        : scopeOf(scope_id, shared);
    // Không đọc được cờ thì để lõi quyết định khi ghi.
    const enabled = await commands.features
      .read(target, ["wiki.prof", "wiki.time", "lang.term"])
      .catch(() => ({
        "wiki.prof": true,
        "wiki.time": false,
        "lang.term": true,
      }));
    if (!valid()) return;
    wikiOff = !enabled["wiki.prof"];
    timed = enabled["wiki.time"];
    termsOn = enabled["lang.term"];
  }

  // Tag để chọn trong «Thêm tag…». Không đọc được thì tác giả vẫn gõ tên, lõi tự dùng lại tag cùng tên.
  async function readTags({ profile }: ReadProfile, valid: () => boolean) {
    if (beside || profile.archived) return;
    const { tags } = await commands
      .wikiTagList({ scope_id: profile.scope_id })
      .catch(() => ({ tags: [] }));
    if (valid() && read?.profile.id === profile.id) knownTags = tags;
  }

  // Truyện đang viết có thể biết sau hồ sơ.
  $effect(() => {
    if (story === null) return;
    let active = true;
    untrack(() => {
      if (read) void readFeatures(read, () => active);
    });
    return () => {
      active = false;
    };
  });

  $effect(() => {
    const title = read?.profile.title;
    if (title) untrack(() => beside?.onnamed(title));
  });

  $effect(() => {
    const current = session(commands);
    const requested = request.id;
    let active = true;
    const valid = () => active && current.folder === commands.vaultFolder();
    read = undefined;
    error = undefined;
    loading = true;
    dialog = undefined;
    naming = false;
    knownTags = [];

    async function show(next: ReadProfile) {
      read = next;
      error = undefined;
      await Promise.all([readFeatures(next, valid), readTags(next, valid)]);
    }
    // Sau lượt ghi: giữ trang đang hiện tới khi có bản mới, để focus không rơi.
    const watcher = {
      onread(next: ReadProfile) {
        if (valid() && read && next.profile.id === read.profile.id)
          void show({
            ...next,
            profile: {
              ...next.profile,
              redirected_from: read.profile.redirected_from,
            },
          });
      },
      onerror(failed: string, reason: unknown) {
        if (valid() && failed === read?.profile.id) error = reason;
      },
      onreplace(wanted: string, old: string) {
        if (!valid() || beside || wanted !== read?.profile.id) return false;
        openReplace(old);
        return true;
      },
    };

    async function load() {
      try {
        if (
          !requested ||
          !/^[a-f\d]{8}-(?:[a-f\d]{4}-){3}[a-f\d]{12}$/i.test(requested)
        )
          return;
        const next = await readProfile(commands, requested);
        if (!valid()) return;
        await show(next);
        const waiting = current.replacing;
        if (valid() && !beside && waiting?.id === next.profile.id) {
          current.replacing = null;
          openReplace(waiting.old);
        }
      } catch (reason) {
        if (
          valid() &&
          !(isAppError(reason) && reason.code === "notfound.object")
        )
          error = reason;
      } finally {
        if (valid()) loading = false;
      }
    }
    current.watchers.add(watcher);
    untrack(() => void load());
    return () => {
      active = false;
      current.watchers.delete(watcher);
    };
  });

  const items = $derived.by((): MenuItem[] => {
    const blocked = commands.readOnly() || wikiOff;
    const archived = read?.profile.archived === true;
    // Hồ sơ Dùng chung theo Wiki của từng Truyện, hộp chọn nói Truyện nào đang tắt.
    const reason = commands.readOnly()
      ? t("wiki_browse.story.read_only")
      : archived
        ? t("wiki_browse.archived")
        : wikiOff && !read?.profile.shared
          ? t("wiki_browse.story.off")
          : undefined;
    return [
      // Lõi từ chối sửa hồ sơ đang ở Lưu trữ.
      ...["rename", "types", "names"].map((command) => ({
        id: command,
        label: t(`wiki_browse.command.${command}`),
        ...(command === "rename" && reason !== undefined
          ? { detail: reason }
          : {}),
        disabled: blocked || archived,
      })),
      // Hồ sơ ở Lưu trữ thì khôi phục trước đã (ca 14).
      ...(archived
        ? []
        : [
            {
              id: "merge",
              label: t("wiki_browse.command.merge"),
              disabled: blocked,
            },
          ]),
      ...(read?.profile.shared ? ["share", "copy"] : ["copy"]).map(
        (command, index) => ({
          id: command,
          label: t(`wiki_browse.command.${command}`),
          detail: reason,
          disabled: reason !== undefined,
          separatorBefore: index === 0,
        }),
      ),
      {
        id: archived ? "restore" : "archive",
        label: t(`wiki_browse.command.${archived ? "restore" : "archive"}`),
        disabled: blocked,
        separatorBefore: true,
      },
    ];
  });

  function openReplace(old: string): void {
    replacing = old;
    dialog = "rename";
  }

  function run(command: string): void {
    replacing = undefined;
    if (command === "restore") writer?.restore();
    else if (command === "share" || command === "copy") stories?.open(command);
    else dialog = command as typeof dialog;
  }

  const tagActions = $derived.by((): TagActions | undefined => {
    if (!writer || beside || read?.profile.archived) return undefined;
    return {
      known: knownTags,
      blocked: commands.readOnly()
        ? t("loi.vault.read_only")
        : wikiOff
          ? t("loi.module.off")
          : undefined,
      onadd: (name) => writer.attachTag(name),
      oncreate: () => {
        // Lượt chưa rõ của lần mở trước có thể thuộc hồ sơ khác, không gửi lại cho hồ sơ này.
        tagOps.reset();
        naming = true;
      },
      onremove: (name) => writer.removeTag(name),
    };
  });

  const tagOps = new PendingOp();
  async function createTag(name: string): Promise<string | undefined> {
    const target = writer;
    if (!target) return undefined;
    try {
      await target.addTag(tagOps, name);
      return undefined;
    } catch (reason) {
      // Lượt ghi lỗi vẫn có thể đã tới lõi: đọc lại để trang nói đúng.
      void target.refresh();
      return errorText(reason);
    }
  }

  function openTag(name: string): void {
    const { view } = session(commands);
    Object.assign(view, newState());
    view.view.tag = tagKey(name);
    commands.navigate({
      page: "feature",
      id: "wiki",
      params: new URLSearchParams(),
    });
  }

  function openBeside(next: string, title: string): void {
    followed = true;
    beside?.onopenprofile(next, title);
  }

  const hidden = $derived(beside && (wikiOff || isWikiOff(error)));

  function closed(unsure: boolean): void {
    dialog = undefined;
    // Lượt ghi lỗi vẫn có thể đã tới lõi: đọc lại để trang nói đúng.
    if (unsure) void writer?.refresh();
  }
</script>

{#snippet sources()}
  {#if read}
    <ProfileSources
      profileId={read.profile.id}
      storyId={read.profile.shared ? null : read.profile.scope_id}
      revision={read}
      linked={beside === undefined}
    />
  {/if}
{/snippet}

{#snippet lines()}
  {#if read && merger}
    <MergeLog
      profile={read.profile}
      {merger}
      disabled={commands.readOnly() || wikiOff}
      onundone={() => screen?.focusHeading()}
    />
  {/if}
{/snippet}

{#snippet languages()}
  <!-- Thuật ngữ không nhận hồ sơ Dùng chung. -->
  {#if read && termsOn && !read.profile.shared}
    <LanguageNames
      profile={read.profile}
      blocked={commands.readOnly()
        ? t("loi.vault.read_only")
        : wikiOff
          ? t("loi.module.off")
          : read.profile.archived
            ? t("wiki_browse.archived")
            : undefined}
    />
  {/if}
{/snippet}

{#snippet tagRow()}
  {#if read}
    <ProfileTags
      tags={read.profile.tags}
      actions={tagActions}
      onopen={beside || read.profile.archived ? undefined : openTag}
    />
  {/if}
{/snippet}

{#snippet scope()}
  {#if read && !read.profile.redirected_from}
    <ProfileScope
      profile={read.profile}
      writer={beside ? undefined : writer}
      locked={commands.readOnly() || read.profile.archived}
      onopenprofile={beside && openBeside}
    />
  {/if}
{/snippet}

{#key id}
  <WikiProfile
    bind:this={screen}
    lead={sources}
    result={page?.result ?? { kind: "not_found" }}
    types={page?.types ?? []}
    sections={page?.sections ?? []}
    situation={loading
      ? "loading"
      : hidden
        ? "off"
        : commands.readOnly()
          ? "read_only"
          : "normal"}
    {profileHref}
    {onback}
    {items}
    {scope}
    {timed}
    beside={beside !== undefined}
    onopenprofile={beside && openBeside}
    oncompose={beside?.oncompose}
    editHref={read && !read.profile.archived && !commands.readOnly() && !wikiOff
      ? editHrefOf(read.profile.id)
      : undefined}
    tags={tagRow}
    note={wikiOff ? t("loi.module.off") : undefined}
    focusTitle={beside === undefined || followed}
    oncommand={beside ? undefined : run}
    lines={beside ? undefined : lines}
    languages={beside ? undefined : languages}
    onretry={retry}
    error={hidden ? undefined : error}
  />
{/key}

{#if read && writer}
  <TagDialog
    bind:open={naming}
    profile={read.profile.title}
    onsubmit={createTag}
  />
  <StoryActions
    bind:this={stories}
    profile={read.profile}
    storyTitle={read.storyTitle}
    {writer}
  />
{/if}

{#if read && writer && merger}
  {#if dialog === "rename"}
    <RenameDialog
      title={read.profile.title}
      {writer}
      {replacing}
      onclosed={closed}
    />
  {:else if dialog === "names"}
    <NamesDialog profile={read.profile} {writer} onclosed={closed} />
  {:else if dialog === "types"}
    <TypesDialog profile={read.profile} {writer} onclosed={closed} />
  {:else if dialog === "merge"}
    <MergeDialog
      profile={read.profile}
      {merger}
      onmovedto={replaceWithProfile}
      onclosed={(unsure: boolean) => {
        dialog = undefined;
        // Hồ sơ đang mở có thể đã gộp đi, nên đọc lại cả trang.
        if (unsure) retry();
      }}
    />
  {:else if dialog === "archive"}
    <ArchiveDialog title={read.profile.title} {writer} onclosed={closed} />
  {/if}
{/if}
