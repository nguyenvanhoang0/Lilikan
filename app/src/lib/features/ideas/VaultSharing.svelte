<!-- Dùng chung ý Thư viện và sao chép ý bất kỳ (phiếu P-F12, P-F38): các Truyện đang dùng, rồi hàng nút cuối cột chi
     tiết. Hai lệnh cũng mở được từ ⋯ đầu cột qua `pick`. -->
<script lang="ts">
  import { tick, type Snippet } from "svelte";
  import { appCommands } from "../../bridge/app-commands";
  import { t } from "../../i18n/translate";
  import { showToast } from "../../shell/toast";
  import type { IdeaUseItem } from "../../types/gen/IdeaUseItem";
  import type { LibraryId } from "../../types/gen/LibraryId";
  import type { OpId } from "../../types/gen/OpId";
  import type { StoryId } from "../../types/gen/StoryId";
  import Button from "../../ui/basic/Button.svelte";
  import Dialog from "../../ui/overlay/Dialog.svelte";
  import StoryDialog from "../../ui/overlay/StoryDialog.svelte";
  import type { AttachOutcome } from "./actions";
  import { message } from "./idea-editor.svelte";
  import type { IdeaScope } from "./ideas";
  import { storyName } from "./labels";
  import { PendingOp } from "../../bridge/pending-op";
  import { noteOff, offerUndo } from "./undo";

  interface Props {
    ideaId: string;
    title: string;
    usedIn: readonly { readonly id: string; readonly title: string }[];
    uses: readonly IdeaUseItem[];
    // Trống khi ý thuộc một Truyện: ý đó không dùng chung.
    stories: readonly IdeaScope[];
    // Nơi nhận bản sao: Thư viện và mọi Truyện, trừ nơi đang chứa ý.
    copyPlaces: readonly IdeaScope[];
    library: LibraryId | null;
    shareable: boolean;
    writable: boolean;
    // Lưu chữ đang gõ trước khi sao chép; không lưu được thì trang đã tự báo.
    settle: () => Promise<boolean>;
    reload: (ideaId: string) => Promise<void>;
    children: Snippet;
  }

  let {
    ideaId,
    title,
    usedIn,
    uses,
    stories,
    copyPlaces,
    library,
    shareable,
    writable,
    settle,
    reload,
    children,
  }: Props = $props();

  const api = appCommands();
  const pending = new PendingOp();
  let heading = $state<HTMLElement>();
  let root = $state<HTMLElement>();
  let mode = $state<"share" | "copy">("share");
  let picking = $state(false);
  // Bản sao có thể về Thư viện, nên hộp nói «nơi nhận» thay cho «Truyện».
  const kind = $derived(mode === "copy" ? "places" : "stories");
  let leaving = $state.raw<IdeaScope>();
  let confirming = $state(false);
  let sending = $state(false);
  let problem = $state("");

  const linked = (storyId: string): number =>
    uses.filter((use) => use.story_id === storyId).length;

  export async function pick(next: "share" | "copy"): Promise<void> {
    if (!writable) return;
    if (next === "copy" && !(await settle())) return;
    pending.reset();
    mode = next;
    picking = true;
  }

  async function rows() {
    const using = new Set(usedIn.map((story) => story.id));
    return Promise.all(
      (mode === "copy" ? copyPlaces : stories).map(async ({ id, label }) => {
        const inLibrary = id === library;
        const on = await api.features.isEnabled(
          inLibrary
            ? { kind: "library", id: id as LibraryId }
            : { kind: "story", id: id as StoryId },
          "idea.quick",
        );
        const off = inLibrary
          ? "ideas.places.off_library"
          : "ideas.stories.off";
        if (!on) return { id, label, reason: t(off) };
        if (mode === "share" && using.has(id))
          return { id, label, reason: t("ideas.share.taken") };
        return { id, label };
      }),
    );
  }

  // Ý đang mở có thể đổi trong lúc chờ, nên giữ ID của lượt.
  async function submit(story: IdeaScope): Promise<AttachOutcome> {
    const idea_id = ideaId;
    const story_id = story.id;
    const copying = mode === "copy";
    try {
      await pending.run(`${mode}:${story_id}`, (op_id): Promise<unknown> =>
        copying
          ? api.ideaCopy({ op_id, idea_id, scope_id: story_id })
          : api.ideaShare({ op_id, idea_id, story_id }),
      );
      await reload(idea_id);
    } catch (error) {
      noteOff(api, error);
      await reload(idea_id);
      return message(error);
    }
    if (copying)
      return () =>
        showToast({ message: t("ideas.copy.done", { story: story.label }) });
    return () =>
      offerUndo(
        api,
        reload,
        t("ideas.share.done", { story: story.label }),
        idea_id,
        (op_id: OpId) => api.ideaUnshare({ op_id, idea_id, story_id }),
      );
  }

  function askLeave(story: IdeaScope): void {
    pending.reset();
    problem = "";
    leaving = story;
    if (linked(story.id)) confirming = true;
    else void leave();
  }

  async function leave(): Promise<void> {
    const story = leaving;
    if (!story || sending) return;
    const idea_id = ideaId;
    const story_id = story.id;
    sending = true;
    problem = "";
    try {
      await pending.run(`unshare:${story_id}`, (op_id) =>
        api.ideaUnshare({ op_id, idea_id, story_id }),
      );
      await reload(idea_id);
    } catch (error) {
      noteOff(api, error);
      await reload(idea_id);
      problem = message(error);
      return;
    } finally {
      sending = false;
    }
    confirming = false;
    // Hàng vừa mất mang theo focus; `Toast` nhớ phần tử đang có focus để trả sau Hoàn tác.
    await tick();
    (heading ?? root?.querySelector<HTMLElement>(".foot button"))?.focus();
    offerUndo(
      api,
      reload,
      t("ideas.unshare.done", { story: story.label }),
      idea_id,
      (op_id: OpId) => api.ideaShare({ op_id, idea_id, story_id }),
    );
  }
</script>

<div class="sharing" bind:this={root} data-idea-sharing>
  {#if usedIn.length}
    <b tabindex="-1" bind:this={heading}>{t("ideas.share.heading")}</b>
    <ul aria-label={t("ideas.share.heading")}>
      {#each usedIn as story (story.id)}
        {@const label = storyName(story.title)}
        <li>
          <span>{label}</span>
          <Button
            iconOnly
            icon={cross}
            label={t("ideas.unshare.named", { story: label })}
            disabled={!writable || sending}
            onclick={() => askLeave({ id: story.id, label })}
          />
        </li>
      {/each}
    </ul>
  {/if}
  {#if problem && !confirming}
    <div role="alert">
      {problem}
      <Button
        label={t("ideas.live.retry")}
        disabled={!writable || sending}
        onclick={() => void leave()}
      />
    </div>
  {/if}
  <div class="foot">
    {#if copyPlaces.length}
      <Button
        label={t("ideas.copy.open")}
        disabled={!writable}
        onclick={() => void pick("copy")}
      />
    {/if}
    {#if shareable && stories.length}
      <Button
        label={t("ideas.share.open")}
        disabled={!writable}
        onclick={() => void pick("share")}
      />
    {/if}
    {@render children()}
  </div>
</div>

{#snippet cross()}×{/snippet}

<StoryDialog
  bind:open={picking}
  title={t(`ideas.${mode}.title`)}
  crumb={t("ideas.attach.crumb", { title })}
  hint={t(`ideas.${mode}.hint`)}
  submitLabel={t(`ideas.${mode}.submit`)}
  labels={{
    search: t(`ideas.${kind}.search`),
    list: t(`ideas.${kind}.label`),
    loading: t(`ideas.${kind}.loading`),
    empty: t("ideas.stories.empty"),
    noMatch: t(`ideas.${kind}.no_match`),
    cancel: t("ideas.attach.cancel"),
    retry: t("ideas.live.retry"),
  }}
  load={rows}
  onsubmit={submit}
  formatError={message}
/>

<Dialog
  bind:open={confirming}
  title={t("ideas.unshare.title", { story: leaving?.label ?? "" })}
  busy={sending}
>
  <p>
    {t("ideas.unshare.linked", { count: leaving ? linked(leaving.id) : 0 })}
  </p>
  {#if problem}<p role="alert">{problem}</p>{/if}
  {#snippet footer()}
    <Button
      label={t("ideas.attach.cancel")}
      disabled={sending}
      onclick={() => (confirming = false)}
    />
    <Button
      variant="primary"
      label={t(problem ? "ideas.live.retry" : "ideas.unshare.open")}
      busy={sending}
      onclick={() => void leave()}
    />
  {/snippet}
</Dialog>

<style>
  .sharing {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
  }

  ul,
  p {
    margin: 0;
    padding: 0;
  }

  li {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-2);
    list-style: none;
  }

  li span {
    min-inline-size: 0;
    overflow-wrap: anywhere;
  }

  .foot {
    display: flex;
    flex-wrap: wrap;
    justify-content: flex-end;
    gap: var(--space-2);
  }
</style>
