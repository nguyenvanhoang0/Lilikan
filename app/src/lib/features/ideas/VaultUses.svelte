<!-- Nơi dùng của ý đang mở trên kho thật (phiếu P-E06). Ghi xong thì `reload` đọc lại ý, nơi dùng và danh sách. -->
<script lang="ts">
  import { tick } from "svelte";
  import { appCommands } from "../../bridge/app-commands";
  import { t } from "../../i18n/translate";
  import { showToast } from "../../shell/toast";
  import type { IdeaDetail } from "../../types/gen/IdeaDetail";
  import type { IdeaUseItem } from "../../types/gen/IdeaUseItem";
  import type { LibraryId } from "../../types/gen/LibraryId";
  import type { IdeaUsingStory } from "../../types/gen/IdeaUsingStory";
  import type { OpId } from "../../types/gen/OpId";
  import Button from "../../ui/basic/Button.svelte";
  import type { AttachOutcome } from "./actions";
  import AttachDialog from "./AttachDialog.svelte";
  import { message } from "./idea-editor.svelte";
  import type { AttachTarget, IdeaScope, IdeaUse, UseCode } from "./ideas";
  import { withDeadline } from "../../bridge/deadline";
  import { PendingOp } from "../../bridge/pending-op";
  import UseList from "./UseList.svelte";
  import { noteOff, offerUndo } from "./undo";
  import { readLooseDrafts, readTargets, toUse } from "./use-targets";
  import VaultSharing from "./VaultSharing.svelte";

  interface Props {
    idea: IdeaDetail;
    title: string;
    items: readonly IdeaUseItem[];
    // Các Truyện đang dùng chung ý, theo `idea_get`.
    usedIn: readonly IdeaUsingStory[];
    stories: readonly IdeaScope[];
    // Nơi nhận bản sao của ý.
    copyPlaces: readonly IdeaScope[];
    library: LibraryId | null;
    writable: boolean;
    settle: () => Promise<boolean>;
    // Không bao giờ ném lỗi: màn tự báo khi đọc lại không được.
    reload: (ideaId: string) => Promise<void>;
  }

  let {
    idea,
    title,
    items,
    usedIn,
    stories,
    copyPlaces,
    library,
    writable,
    settle,
    reload,
  }: Props = $props();

  const api = appCommands();
  const pending = new PendingOp();
  let root = $state<HTMLElement>();
  let heading = $state<HTMLElement>();
  let attaching = $state(false);
  let sharing = $state<{ pick(mode: "share" | "copy"): Promise<void> }>();
  let sending = $state(false);
  // Trạng thái vừa chọn hiện ngay; lưu lỗi thì trở về trạng thái đã đọc.
  let choice = $state.raw<{ useId: string; code: UseCode }>();
  let failure = $state.raw<{ problem: string; retry: () => void }>();

  // Truyện đang bật Timeline trong các nơi dùng là cảnh; chưa đọc được thì coi như tắt.
  let withTimeline = $state.raw<ReadonlySet<string>>(new Set());
  $effect(() => {
    const ids = [...new Set(items.flatMap(({ story_id }) => story_id ?? []))];
    let live = true;
    void Promise.all(
      ids.map((id) =>
        api.features
          .isEnabled({ kind: "story", id }, "tl.lin")
          .catch(() => false),
      ),
    ).then((on) => {
      if (live) withTimeline = new Set(ids.filter((_, index) => on[index]));
    });
    return () => {
      live = false;
    };
  });

  const uses = $derived(
    items.map((item) => {
      const use = toUse(item, idea.scope_id, (id) => withTimeline.has(id));
      return choice?.useId === use.use_id
        ? { ...use, use_code: choice.code }
        : use;
    }),
  );
  const own = $derived(stories.filter((story) => story.id === idea.scope_id));
  // Ý Thư viện gắn được vào nháp rời; lõi không nhận nháp rời cho ý của một Truyện.
  const places = $derived(
    own.length
      ? own
      : [{ id: idea.scope_id, label: t("ideas.attach.loose") }, ...stories],
  );

  // Gắn hay lấy lại nơi dùng ở Truyện chưa dùng ý thì lõi cho Truyện đó dùng ý luôn (P-M61); màn phải nói ra.
  const shareable = $derived(!own.length);

  // Hai lệnh của ⋯ đầu cột chi tiết.
  export function pick(mode: "share" | "copy"): void {
    void sharing?.pick(mode);
  }

  async function write(
    key: string,
    send: (opId: OpId) => Promise<unknown>,
    done?: () => Promise<void>,
  ): Promise<void> {
    if (sending) return;
    sending = true;
    failure = undefined;
    const ideaId = idea.id;
    try {
      await pending.run(key, send);
      await withDeadline(reload(ideaId));
      await done?.();
    } catch (error) {
      noteOff(api, error);
      await withDeadline(reload(ideaId));
      failure = {
        problem: message(error),
        retry: () => void write(key, send, done),
      };
    } finally {
      choice = undefined;
      sending = false;
    }
  }

  function set({ use_id }: IdeaUse, use_code: UseCode): void {
    if (sending) return;
    choice = { useId: use_id, code: use_code };
    void write(`set:${use_id}:${use_code}`, (op_id) =>
      api.ideaUseSet({ op_id, use_id, use_code }),
    );
  }

  async function restore(
    op_id: OpId,
    idea_id: string,
    use_id: string,
    place: IdeaScope | undefined,
  ): Promise<void> {
    const before = place && (await api.ideaGet({ idea_id }));
    await api.ideaUseRestore({ op_id, use_id });
    if (place && !before?.used_in.some((story) => story.id === place.id))
      showToast({
        message: t("ideas.share.returned", { story: place.label }),
      });
  }

  function detach({ use_id, target_label: target }: IdeaUse): void {
    const ideaId = idea.id;
    const { story_id, story_title } =
      items.find((row) => row.use_id === use_id) ?? {};
    const place =
      shareable && story_id
        ? { id: story_id, label: story_title ?? "" }
        : undefined;
    void write(
      `detach:${use_id}`,
      (op_id) => api.ideaUseDetach({ op_id, use_id }),
      async () => {
        // `Toast` nhớ phần tử đang có focus để trả sau Hoàn tác, nên đặt focus trước.
        await tick();
        heading?.focus();
        offerUndo(
          api,
          reload,
          t("ideas.detail.detached", { target }),
          ideaId,
          (op_id) => restore(op_id, ideaId, use_id, place),
        );
      },
    );
  }

  function open(use: IdeaUse): void {
    const item = items.find((row) => row.use_id === use.use_id);
    if (!item?.open_doc_id) return;
    // Không import `app/router`: router chờ sổ đăng ký, còn sổ đăng ký nạp chính màn này.
    const target = [item.context_id, item.open_doc_id].map(encodeURIComponent);
    globalThis.location.hash = `#/studio/${target.join("/")}`;
  }

  function openTimeline(storyId: string): void {
    const query = new URLSearchParams({ story: storyId });
    globalThis.location.hash = `#/p/timeline?${query.toString()}`;
  }

  async function attach(
    { id: target_id, label: target }: AttachTarget,
    storyId: string,
  ): Promise<AttachOutcome> {
    const idea_id = idea.id;
    const story = shareable
      ? stories.find(({ id }) => id === storyId)
      : undefined;
    const joins = story && !usedIn.some(({ id }) => id === story.id);
    try {
      const { use_id, created } = await pending.run(
        `attach:${target_id}`,
        (op_id) => api.ideaUseAttach({ op_id, idea_id, target_id }),
      );
      await withDeadline(reload(idea_id));
      if (created)
        return () =>
          offerUndo(
            api,
            reload,
            joins
              ? t("ideas.attach.done_shared", { target, story: story.label })
              : t("ideas.attach.done", { target }),
            idea_id,
            (op_id) => api.ideaUseDetach({ op_id, use_id }),
          );
      // Không có Hoàn tác: nó sẽ gỡ mất nơi dùng đã gắn từ trước.
      return () => {
        root
          ?.querySelector<HTMLElement>(
            `[data-use="${CSS.escape(use_id)}"] button`,
          )
          ?.focus();
        showToast({ message: t("ideas.attach.exists", { target }) });
      };
    } catch (error) {
      noteOff(api, error);
      await withDeadline(reload(idea_id));
      return message(error);
    }
  }
</script>

<section bind:this={root} data-idea-uses>
  <UseList
    {uses}
    writable={writable && !sending}
    bind:heading
    onuse={set}
    onopen={open}
    ontimeline={openTimeline}
    ondetach={detach}
  />
  {#if failure}
    {@const { problem, retry } = failure}
    <div role="alert">
      {problem}
      <Button
        label={t("ideas.live.retry")}
        disabled={!writable || sending}
        onclick={retry}
      />
    </div>
  {/if}
  <VaultSharing
    bind:this={sharing}
    ideaId={idea.id}
    {title}
    {usedIn}
    uses={items}
    {stories}
    {copyPlaces}
    {library}
    {shareable}
    writable={writable && !sending}
    {settle}
    {reload}
  >
    <Button
      variant="primary"
      label={t("ideas.detail.attach")}
      disabled={!writable || sending || places.length === 0}
      onclick={() => {
        pending.reset();
        attaching = true;
      }}
    />
  </VaultSharing>
</section>

<AttachDialog
  bind:open={attaching}
  {title}
  stories={places}
  looseId={shareable ? idea.scope_id : undefined}
  attached={items}
  load={(placeId: string) =>
    shareable && placeId === idea.scope_id
      ? readLooseDrafts(api)
      : readTargets(api, placeId)}
  onsubmit={attach}
/>

<style>
  section {
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
  }
</style>
