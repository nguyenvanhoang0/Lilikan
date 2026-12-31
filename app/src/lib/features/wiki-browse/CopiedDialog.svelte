<!-- Hộp sau khi sao chép hồ sơ sang Truyện khác (phiếu P-F16): nêu tên từng phần không chép được trước, rồi mới hỏi có
     Lưu trữ bản cũ không. Hồ sơ Dùng chung còn phục vụ Truyện khác nên không hỏi. -->
<script lang="ts">
  import { untrack } from "svelte";
  import { PendingOp } from "../../bridge/pending-op";
  import { t } from "../../i18n/translate";
  import { showToast } from "../../shell/toast";
  import type { WikiProfileCopyRes } from "../../types/gen/WikiProfileCopyRes";
  import { profileHref } from "./live";
  import ProfileDialog from "./ProfileDialog.svelte";
  import type { ProfileWriter, StoryChoice } from "./profile-writer";

  interface Props {
    name: string;
    story: StoryChoice;
    result: WikiProfileCopyRes;
    // Truyện giữ bản cũ; `null` khi bản cũ ở Dùng chung.
    place: string | null;
    writer: ProfileWriter;
    onclosed: (unsure: boolean) => void;
  }

  let { name, story, result, place, writer, onclosed }: Props = $props();

  const target = untrack(() => writer);
  const ops = new PendingOp();

  // Chạy trước thông báo Lưu trữ, nên thông báo đó thay câu này.
  function closed(unsure: boolean): void {
    // Nút của thông báo còn bấm được khi hộp này đã gỡ, lúc đó không đọc được props nữa.
    const href = profileHref(result.profile_id);
    showToast({
      message: t("wiki_browse.toast.copied", { name, story: story.label }),
      viewLabel: t("wiki_browse.toast.copied_open"),
      onview: () => (globalThis.location.hash = href),
    });
    onclosed(unsure);
  }
</script>

{#snippet omitted(message: string, names: readonly string[])}
  {#if names.length > 0}
    <p>{message}</p>
    <ul>
      {#each names as text, index (index)}<li>{text}</li>{/each}
    </ul>
  {/if}
{/snippet}

<ProfileDialog
  title={t("wiki_browse.copied.title", { name, story: story.label })}
  primary={place === null ? undefined : t("wiki_browse.copied.archive")}
  close={t(
    place === null ? "wiki_browse.dialog.done" : "wiki_browse.copied.keep",
  )}
  closeFirst
  onsubmit={place === null ? undefined : () => target.archive(ops)}
  onclosed={closed}
>
  <p>{t("wiki_browse.copied.body", { story: story.label })}</p>
  {#if result.replayed}
    <p>{t("wiki_browse.copied.unknown")}</p>
  {:else}
    {@render omitted(
      t("wiki_browse.copied.refs", { story: story.label }),
      result.omitted_refs.map(
        ({ title }) => title.trim() || t("wiki_browse.deleted"),
      ),
    )}
    {@render omitted(
      t("wiki_browse.copied.fields", { story: story.label }),
      result.omitted_fields.map((field) => field.name),
    )}
  {/if}
  <p>{t("wiki_browse.copy.left")}</p>
  {#if place !== null}
    <p>{t("wiki_browse.copied.ask", { place })}</p>
  {/if}
</ProfileDialog>

<style>
  /* Chỉ danh sách cuộn, nên câu hỏi và hai nút luôn ở trong hộp. */
  ul {
    max-block-size: calc(var(--space-8) * 2);
    margin: 0;
    padding-inline-start: var(--space-5);
    overflow-y: auto;
    overflow-wrap: anywhere;
  }
</style>
