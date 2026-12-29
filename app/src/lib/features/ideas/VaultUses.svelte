<!-- Nơi dùng của ý đang mở trên kho thật (phiếu P-E06). Ghi xong thì `reload` đọc lại ý, nơi dùng và danh sách. -->
<script lang="ts">
  import { tick } from "svelte";
  import { appCommands } from "../../bridge/app-commands";
  import { isAppError } from "../../bridge/gen/commands";
  import { t } from "../../i18n/translate";
  import { showToast } from "../../shell/toast";
  import type { IdeaDetail } from "../../types/gen/IdeaDetail";
  import type { IdeaUseItem } from "../../types/gen/IdeaUseItem";
  import type { OpId } from "../../types/gen/OpId";
  import Button from "../../ui/basic/Button.svelte";
  import type { AttachOutcome } from "./actions";
  import AttachDialog from "./AttachDialog.svelte";
  import { message } from "./idea-editor.svelte";
  import type { AttachTarget, IdeaScope, IdeaUse, UseCode } from "./ideas";
  import { PendingOp } from "./pending-op";
  import UseList from "./UseList.svelte";
  import { readTargets, toUse } from "./use-targets";

  interface Props {
    idea: IdeaDetail;
    title: string;
    items: readonly IdeaUseItem[];
    stories: readonly IdeaScope[];
    writable: boolean;
    // Không bao giờ ném lỗi: màn tự báo khi đọc lại không được.
    reload: (ideaId: string) => Promise<void>;
  }

  let { idea, title, items, stories, writable, reload }: Props = $props();

  const api = appCommands();
  const pending = new PendingOp();
  let root = $state<HTMLElement>();
  let heading = $state<HTMLElement>();
  let attaching = $state(false);
  let sending = $state(false);
  // Trạng thái vừa chọn hiện ngay; lưu lỗi thì trở về trạng thái đã đọc.
  let choice = $state.raw<{ useId: string; code: UseCode }>();
  let failure = $state.raw<{ problem: string; retry: () => void }>();

  const uses = $derived(
    items.map((item) => {
      const use = toUse(item, idea.scope_id);
      return choice?.useId === use.use_id
        ? { ...use, use_code: choice.code }
        : use;
    }),
  );
  const own = $derived(stories.filter((story) => story.id === idea.scope_id));

  function noteOff(error: unknown): void {
    if (isAppError(error) && error.code === "module.off")
      api.features.invalidate();
  }

  // Hoàn tác vẫn chạy khi tác giả đã mở ý khác, nên giữ riêng lượt gửi và ID ý.
  function offerUndo(
    note: string,
    ideaId: string,
    send: (opId: OpId) => Promise<unknown>,
  ): void {
    const op = new PendingOp();
    async function undo(): Promise<void> {
      try {
        await op.run("undo", send);
        await reload(ideaId);
      } catch (error) {
        noteOff(error);
        await reload(ideaId);
        const code = isAppError(error) ? error.code : undefined;
        if (code === "conflict.state" || code === "notfound.archived")
          showToast({ message: await refusal(ideaId) });
        else showToast({ message: message(error), onundo: () => void undo() });
      }
    }
    showToast({ message: note, onundo: () => void undo() });
  }

  async function refusal(ideaId: string): Promise<string> {
    try {
      const { idea } = await api.ideaGet({ idea_id: ideaId });
      return t(
        idea.archived ? "ideas.detail.archived" : "ideas.detail.replaced",
      );
    } catch (error) {
      return message(error);
    }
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
      await reload(ideaId);
      await done?.();
    } catch (error) {
      noteOff(error);
      await reload(ideaId);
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

  function detach({ use_id, target_label: target }: IdeaUse): void {
    const ideaId = idea.id;
    void write(
      `detach:${use_id}`,
      (op_id) => api.ideaUseDetach({ op_id, use_id }),
      async () => {
        // `Toast` nhớ phần tử đang có focus để trả sau Hoàn tác, nên đặt focus trước.
        await tick();
        heading?.focus();
        offerUndo(t("ideas.detail.detached", { target }), ideaId, (op_id) =>
          api.ideaUseRestore({ op_id, use_id }),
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

  async function attach({
    id: target_id,
    label: target,
  }: AttachTarget): Promise<AttachOutcome> {
    const idea_id = idea.id;
    try {
      const { use_id, created } = await pending.run(
        `attach:${target_id}`,
        (op_id) => api.ideaUseAttach({ op_id, idea_id, target_id }),
      );
      await reload(idea_id);
      if (created)
        return () =>
          offerUndo(t("ideas.attach.done", { target }), idea_id, (op_id) =>
            api.ideaUseDetach({ op_id, use_id }),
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
      noteOff(error);
      await reload(idea_id);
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
  <div class="foot">
    <Button
      variant="primary"
      label={t("ideas.detail.attach")}
      disabled={!writable || sending || stories.length === 0}
      onclick={() => {
        pending.reset();
        attaching = true;
      }}
    />
  </div>
</section>

<AttachDialog
  bind:open={attaching}
  {title}
  stories={own.length ? own : stories}
  attached={items}
  load={(storyId: string) => readTargets(api, storyId)}
  onsubmit={attach}
/>

<style>
  section {
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
  }

  .foot {
    display: flex;
    justify-content: flex-end;
  }
</style>
