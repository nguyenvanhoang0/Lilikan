<!-- «Dùng trong Truyện…» và «Sao chép sang Truyện…» của hồ sơ (phiếu P-F16). -->
<script lang="ts">
  import { appCommands } from "../../bridge/app-commands";
  import { isAppError } from "../../bridge/gen/commands";
  import { PendingOp } from "../../bridge/pending-op";
  import { t } from "../../i18n/translate";
  import type { WikiProfileCopyRes } from "../../types/gen/WikiProfileCopyRes";
  import type { WikiProfileGetRes } from "../../types/gen/WikiProfileGetRes";
  import StoryDialog from "../../ui/overlay/StoryDialog.svelte";
  import { readShelfStories } from "../../workspace/shelf-pages";
  import CopiedDialog from "./CopiedDialog.svelte";
  import { errorText, scopeOf } from "./live";
  import type { ProfileWriter, StoryChoice } from "./profile-writer";

  interface Props {
    profile: WikiProfileGetRes;
    storyTitle: string | null;
    writer: ProfileWriter;
  }

  let { profile, storyTitle, writer }: Props = $props();

  const commands = appCommands();
  // Giữ qua các lần mở hộp: lượt sao chép mất phản hồi rồi mở lại vẫn gửi đúng lượt cũ, không ra bản thứ hai.
  const ops = new PendingOp();
  let mode = $state<"share" | "copy">("share");
  let picking = $state(false);
  let copied = $state.raw<{
    name: string;
    story: StoryChoice;
    result: WikiProfileCopyRes;
  }>();

  export function open(next: "share" | "copy"): void {
    mode = next;
    picking = true;
  }

  async function rows() {
    const using = new Set(profile.used_in.map(({ id }) => id));
    const { stories } = await readShelfStories((req) =>
      commands.libShelfList(req),
    );
    return Promise.all(
      stories.map(async ({ story_id: id, title: label }) => {
        if (id === profile.scope_id)
          return { id, label, reason: t("wiki_browse.story.here") };
        if (mode === "share" && using.has(id))
          return { id, label, reason: t("wiki_browse.story.taken") };
        // Không đọc được cờ thì để lõi quyết định khi ghi.
        const on = await commands.features
          .isEnabled(scopeOf(id, false), "wiki.prof")
          .catch(() => true);
        return on
          ? { id, label }
          : { id, label, reason: t("wiki_browse.story.off") };
      }),
    );
  }

  async function submit(story: StoryChoice): Promise<string | (() => void)> {
    const target = writer;
    const name = profile.title;
    try {
      if (mode === "share") return await target.setShared(ops, story, true);
      const result = await target.copy(ops, story);
      return () => (copied = { name, story, result });
    } catch (error) {
      void target.refresh();
      // Truyện đã dùng thì lõi nhận luôn, nên hai lượt này chỉ bị từ chối khi hồ sơ vừa vào Lưu trữ.
      return isAppError(error) && error.code === "conflict.state"
        ? t("wiki_browse.story.archived")
        : errorText(error);
    }
  }
</script>

<StoryDialog
  bind:open={picking}
  title={t(`wiki_browse.${mode}.title`)}
  crumb={t("wiki_browse.story.crumb", { name: profile.title })}
  hint={t(`wiki_browse.${mode}.hint`)}
  note={t(
    mode === "share" ? "wiki_browse.share.limits" : "wiki_browse.copy.left",
  )}
  submitLabel={t(`wiki_browse.${mode}.submit`)}
  labels={{
    search: t("wiki_browse.story.search"),
    list: t("wiki_browse.story.label"),
    loading: t("wiki_browse.story.loading"),
    empty: t("wiki_browse.story.empty"),
    noMatch: t("wiki_browse.story.no_match"),
    cancel: t("wiki_browse.dialog.cancel"),
    retry: t("wiki_browse.retry"),
  }}
  load={rows}
  onsubmit={submit}
  formatError={errorText}
/>

{#if copied}
  <CopiedDialog
    {...copied}
    place={profile.shared
      ? null
      : (storyTitle ?? t("wiki_browse.filter.source_story"))}
    {writer}
    onclosed={(unsure: boolean) => {
      copied = undefined;
      if (unsure) void writer.refresh();
    }}
  />
{/if}
