<!-- Màn `wiki-edit?id=<id>&section=<mã mục>`: đọc hồ sơ của kho rồi mở phiên soạn (phiếu P-E31). -->
<script lang="ts">
  import { untrack } from "svelte";
  import { appCommands } from "../../bridge/app-commands";
  import { t } from "../../i18n/translate";
  import type { FeatureViewProps } from "../../shell/registry";
  import EmptyState from "../../ui/basic/EmptyState.svelte";
  import ErrorState from "../../ui/basic/ErrorState.svelte";
  import LoadingState from "../../ui/basic/LoadingState.svelte";
  import { EditSession } from "./edit-session.svelte";
  import { hasCode, scopeOf } from "./live-profile";
  import LiveEditor from "./LiveEditor.svelte";

  let { params, onback }: FeatureViewProps = $props();

  const commands = appCommands();
  const id = $derived(params.get("id"));
  const section = $derived(params.get("section") ?? undefined);
  let session = $state.raw<EditSession>();
  let flags = $state.raw({ wiki: true, timed: false });
  let loading = $state(true);
  let error = $state.raw<unknown>();
  let attempt = $state(0);
  const request = $derived({ id, attempt });

  $effect(() => {
    const wanted = request.id;
    const folder = commands.vaultFolder();
    let active = true;
    const valid = () => active && commands.vaultFolder() === folder;
    session = undefined;
    error = undefined;
    loading = true;

    async function load(): Promise<void> {
      try {
        // Địa chỉ gõ tay sai dạng thì lõi báo lỗi chung; ở đây nói là không có hồ sơ.
        if (
          !wanted ||
          !/^[\da-f]{8}(-[\da-f]{4}){3}-[\da-f]{12}$/i.test(wanted)
        )
          return;
        const read = await commands.wikiProfileGet({ profile_id: wanted });
        const scope = scopeOf(read);
        // Không đọc được cờ thì để lõi quyết định khi ghi.
        const isOn = (key: string, otherwise: boolean) =>
          commands.features.isEnabled(scope, key).catch(() => otherwise);
        const [wiki, timed] = await Promise.all([
          isOn("wiki.prof", true),
          isOn("wiki.time", false),
        ]);
        if (!valid()) return;
        flags = { wiki, timed };
        session = new EditSession(commands, read);
        void session.loadDefinitions();
      } catch (reason) {
        if (valid() && !hasCode(reason, "notfound.object")) error = reason;
      } finally {
        if (valid()) loading = false;
      }
    }
    untrack(() => void load());
    return () => {
      active = false;
    };
  });
</script>

{#if session}
  {#key `${session.id} ${section}`}
    <LiveEditor
      {session}
      timed={flags.timed}
      wikiOn={flags.wiki}
      readOnly={commands.readOnly()}
      startSection={section}
      {onback}
    />
  {/key}
{:else if error}
  <ErrorState {error} onretry={() => attempt++} />
{:else if loading}
  <LoadingState label={t("wiki_edit.live.loading")} />
{:else}
  <EmptyState title={t("wiki_edit.not_found")} />
{/if}
