<!-- Hộp «Đổi tên» (phiếu P-E05, P-F21; A20 mục 2). Ô thay chữ không chọn sẵn; danh sách chỗ thay đọc từ lõi lúc mở hộp.
     `replacing`: chỉ thay chữ của tên cũ còn sót trong bài, tên hồ sơ giữ nguyên. -->
<script lang="ts">
  import { onMount, tick, untrack } from "svelte";
  import { SvelteSet } from "svelte/reactivity";
  import { PendingOp } from "../../bridge/pending-op";
  import { isAppError } from "../../bridge/gen/commands";
  import { t } from "../../i18n/translate";
  import type { WikiProfileRenamePreviewRes } from "../../types/gen/WikiProfileRenamePreviewRes";
  import Button from "../../ui/basic/Button.svelte";
  import Checkbox from "../../ui/basic/Checkbox.svelte";
  import TextField from "../../ui/basic/TextField.svelte";
  import { isComposing } from "../../ui/overlay/keyboard";
  import { retyped } from "../../workspace/pending-form.svelte";
  import { errorText } from "./live";
  import NoticeBand from "./NoticeBand.svelte";
  import ProfileDialog from "./ProfileDialog.svelte";
  import type { Announce, ProfileWriter } from "./profile-writer";
  import {
    behindLine,
    chosenPlaces,
    countPlaces,
    formatCount,
    otherNames,
    placeGroups,
    skippedLines,
  } from "./rename-plan";
  import RenamePlaces from "./RenamePlaces.svelte";

  interface Props {
    title: string;
    writer: ProfileWriter;
    replacing?: string;
    onclosed: (unsure: boolean) => void;
  }

  let { title, writer, replacing, onclosed }: Props = $props();

  // Giữ tên lúc mở hộp: `title` đã là tên mới trước khi hộp đóng xong.
  const before = untrack(() => title);
  const target = untrack(() => writer);
  const textOnly = untrack(() => replacing !== undefined);
  const old = untrack(() => replacing ?? title);
  const ops = new PendingOp();
  let name = $state(before);
  let keepOld = $state(true);
  let replaceText = $state(untrack(() => textOnly));
  let preview = $state.raw<WikiProfileRenamePreviewRes>();
  let failure = $state.raw<unknown>();
  // Bài đã đổi từ lần xem trước nên lõi từ chối; danh sách đang hiện là bản vừa đọc lại.
  let outdated = $state(false);
  let sending = $state(false);
  const dropped = new SvelteSet<string>();
  let box: { submit(): Promise<void>; leave(next: Announce): void };
  let mounted = true;

  const next = $derived(name.trim());
  const docs = $derived(preview?.docs ?? []);
  const total = $derived(countPlaces(docs, new Set()));
  const replaces = $derived(replaceText && total > 0);
  const chosen = $derived(replaces ? countPlaces(docs, dropped) : 0);
  const groups = $derived(placeGroups(docs));
  const skipped = $derived(skippedLines(preview?.skipped ?? []));
  // Thông báo sau khi đổi tên mất khi tác giả chuyển phiên bản, nên tên cũ còn trong bài phải thay được từ đây
  // (ca 3c, 7c). Đang gõ tên mới thì chưa mời, vì lượt này thay bằng tên đang có.
  const others = $derived(
    textOnly || next !== before ? [] : otherNames(preview?.skipped ?? []),
  );
  const otherLines = $derived(
    skippedLines(preview?.skipped ?? [], ["other_name"]),
  );
  const behind = $derived(
    behindLine(
      docs.filter(({ main_behind }) => main_behind).map(({ doc }) => doc),
      old,
    ),
  );

  async function look(): Promise<void> {
    failure = undefined;
    try {
      const found = await target.previewRename(textOnly ? old : undefined);
      if (mounted) preview = found;
    } catch (error) {
      if (mounted) failure = error;
    }
  }

  async function submit(): Promise<Announce | false> {
    outdated = false;
    sending = true;
    try {
      return await target.rename(ops, {
        title: next,
        keepOld,
        old,
        textOnly,
        places: replaces ? chosenPlaces(docs, dropped) : [],
        ...(preview && !failure ? { left: total - chosen } : {}),
      });
    } catch (error) {
      if (
        chosen === 0 ||
        !(isAppError(error) && error.code === "conflict.stale")
      )
        throw error;
      // Chỗ đã bỏ chọn vẫn bỏ chọn; tác giả xem lại rồi mới gửi.
      await look();
      outdated = true;
      return false;
    } finally {
      sending = false;
    }
  }

  // Hộp này gỡ xong thì hộp thay chữ mới mở, để hai hộp không là một.
  const replaceOther = (name: string) =>
    box.leave(() => void tick().then(() => target.replaceRest(name)));

  onMount(() => {
    void look();
    return () => {
      mounted = false;
    };
  });

  function onkeydown(event: KeyboardEvent): void {
    if (event.key !== "Enter" || isComposing(event)) return;
    event.preventDefault();
    void box.submit();
  }
</script>

{#snippet again()}
  <Button label={t("wiki_browse.retry")} onclick={() => void look()} />
{/snippet}

<ProfileDialog
  bind:this={box}
  selectOnOpen
  title={t(
    textOnly ? "wiki_browse.rename.title_text" : "wiki_browse.rename.title",
    { name: old },
  )}
  primary={t(
    textOnly ? "wiki_browse.rename.submit_text" : "wiki_browse.rename.submit",
  )}
  close={t("wiki_browse.dialog.cancel")}
  size={replaces ? "preview" : "medium"}
  disabled={textOnly ? chosen === 0 : next === "" || next === before}
  dirty={!textOnly && retyped(name, before)}
  leftMessage={t("wiki_browse.rename.left_failed", { name: old })}
  onsubmit={submit}
  {onclosed}
>
  {#if !textOnly}
    <!-- svelte-ignore a11y_no_static_element_interactions -->
    <div {onkeydown}>
      <TextField
        label={t("wiki_browse.rename.new_name")}
        disabled={sending}
        bind:value={name}
      />
    </div>
    <p class="note">{t("wiki_browse.rename.hint")}</p>
    <div class="checks">
      <Checkbox
        label={t("wiki_browse.rename.keep_old")}
        disabled={sending}
        bind:checked={keepOld}
      />
      <Checkbox
        label={total > 0
          ? t("wiki_browse.rename.replace", { count: formatCount(total) })
          : t("wiki_browse.rename.replace_none")}
        disabled={sending || total === 0}
        bind:checked={replaceText}
      />
    </div>
  {/if}
  {#if failure}
    <NoticeBand
      tone="warn"
      message={t("wiki_browse.rename.look_failed", {
        reason: errorText(failure),
      })}
      actions={again}
    />
  {:else if !preview}
    <p class="note" role="status">{t("wiki_browse.rename.looking")}</p>
  {:else if total === 0}
    <p class="note">{t("wiki_browse.rename.no_places", { name: old })}</p>
  {/if}
  {#if outdated}
    <NoticeBand tone="warn" message={t("wiki_browse.rename.stale")} />
  {/if}
  {#if replaces}
    <p class="head">
      {t("wiki_browse.rename.places", {
        count: formatCount(chosen),
        old,
        new: next || "…",
      })}
    </p>
    <RenamePlaces {groups} name={next} {dropped} disabled={sending} />
    <p class="note">{t("wiki_browse.rename.scope", { name: old })}</p>
    {#if behind}<p class="note">{behind}</p>{/if}
  {/if}
  {#if (replaces || textOnly) && skipped.length > 0}
    <div class="note">
      <p>{t("wiki_browse.rename.skipped.title")}</p>
      <ul>
        {#each skipped as line (line)}<li>{line}</li>{/each}
      </ul>
    </div>
  {/if}
  {#if others.length > 0}
    <div class="others">
      {#if !replaces}
        {#each otherLines as line (line)}
          <p class="note">{line}</p>
        {/each}
      {/if}
      {#each others as other (other)}
        <Button
          label={t("wiki_browse.rename.title_text", { name: other })}
          disabled={sending}
          onclick={() => replaceOther(other)}
        />
      {/each}
    </div>
  {/if}
  {#if sending && chosen > 0}
    <p class="note" role="status">
      {t("wiki_browse.rename.sending", { count: formatCount(chosen) })}
    </p>
  {/if}
</ProfileDialog>

<style>
  .checks {
    display: flex;
    flex-wrap: wrap;
    gap: 0 var(--space-5);
  }

  .others {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-2);
  }

  .others p {
    flex-basis: 100%;
    margin: 0;
  }

  .head {
    font-size: var(--font-size-secondary);
    font-weight: var(--font-weight-strong);
    line-height: var(--line-height-secondary);
    overflow-wrap: anywhere;
  }

  ul {
    margin: 0;
    padding-inline-start: var(--space-5);
  }

  li {
    overflow-wrap: anywhere;
  }
</style>
