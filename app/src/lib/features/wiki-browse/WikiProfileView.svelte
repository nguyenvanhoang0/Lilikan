<script lang="ts">
  import { untrack } from "svelte";
  import { appCommands } from "../../bridge/app-commands";
  import { isAppError } from "../../bridge/gen/commands";
  import { t } from "../../i18n/translate";
  import type { FeatureViewProps } from "../../shell/registry";
  import type { MenuItem } from "../../ui/overlay/menu";
  import ArchiveDialog from "./ArchiveDialog.svelte";
  import NamesDialog from "./NamesDialog.svelte";
  import { ProfileWriter } from "./profile-writer";
  import RenameDialog from "./RenameDialog.svelte";
  import TypesDialog from "./TypesDialog.svelte";
  import WikiProfile from "./WikiProfile.svelte";
  import {
    pageOf,
    editHref as editHrefOf,
    profileHref,
    readProfile,
    scopeOf,
    session,
    type ReadProfile,
  } from "./live";
  let { params, onback }: FeatureViewProps = $props();
  const commands = appCommands();
  const id = $derived(params.get("id"));
  let read = $state.raw<ReadProfile>();
  let loading = $state(true);
  let error = $state.raw<unknown>();
  let attempt = $state(0);
  let wikiOff = $state(false);
  let dialog = $state<"rename" | "names" | "types" | "archive">();
  const retry = () => attempt++;
  const request = $derived({ id, attempt });
  const page = $derived(read && pageOf(read.profile, read.storyTitle));
  // Ghi theo ID lõi trả, không theo ID ở địa chỉ.
  const writer = $derived(read && new ProfileWriter(commands, read.profile));

  $effect(() => {
    const current = session(commands);
    const requested = request.id;
    let active = true;
    const valid = () => active && current.folder === commands.vaultFolder();
    read = undefined;
    error = undefined;
    loading = true;
    dialog = undefined;

    async function show(next: ReadProfile) {
      read = next;
      error = undefined;
      const { scope_id, shared } = next.profile;
      // Không đọc được cờ thì để lõi quyết định khi ghi.
      const enabled = await commands.features
        .isEnabled(scopeOf(scope_id, shared), "wiki.prof")
        .catch(() => true);
      if (valid()) wikiOff = !enabled;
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
    };

    async function load() {
      try {
        if (
          !requested ||
          !/^[a-f\d]{8}-(?:[a-f\d]{4}-){3}[a-f\d]{12}$/i.test(requested)
        )
          return;
        const next = await readProfile(commands, requested);
        if (valid()) await show(next);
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
    return [
      // Lõi từ chối sửa hồ sơ đang ở Lưu trữ.
      ...["rename", "types", "names"].map((command) => ({
        id: command,
        label: t(`wiki_browse.command.${command}`),
        disabled: blocked || archived,
      })),
      {
        id: archived ? "restore" : "archive",
        label: t(`wiki_browse.command.${archived ? "restore" : "archive"}`),
        disabled: blocked,
        separatorBefore: true,
      },
    ];
  });

  function run(command: string): void {
    if (command === "restore") writer?.restore();
    else dialog = command as typeof dialog;
  }

  function closed(unsure: boolean): void {
    dialog = undefined;
    // Lượt ghi lỗi vẫn có thể đã tới lõi: đọc lại để trang nói đúng.
    if (unsure) void writer?.refresh();
  }
</script>

{#key id}
  <WikiProfile
    result={page?.result ?? { kind: "not_found" }}
    types={page?.types ?? []}
    sections={page?.sections ?? []}
    situation={loading
      ? "loading"
      : commands.readOnly()
        ? "read_only"
        : "normal"}
    {profileHref}
    {onback}
    {items}
    editHref={read && !read.profile.archived && !commands.readOnly() && !wikiOff
      ? editHrefOf(read.profile.id)
      : undefined}
    note={wikiOff ? t("loi.module.off") : undefined}
    focusTitle
    oncommand={run}
    onretry={retry}
    {error}
  />
{/key}

{#if read && writer}
  {#if dialog === "rename"}
    <RenameDialog title={read.profile.title} {writer} onclosed={closed} />
  {:else if dialog === "names"}
    <NamesDialog profile={read.profile} {writer} onclosed={closed} />
  {:else if dialog === "types"}
    <TypesDialog profile={read.profile} {writer} onclosed={closed} />
  {:else if dialog === "archive"}
    <ArchiveDialog title={read.profile.title} {writer} onclosed={closed} />
  {/if}
{/if}
