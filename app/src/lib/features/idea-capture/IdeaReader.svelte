<!-- Đọc trọn một ý ngay trong cột cạnh bản văn (phiếu P-F45, hàng 17), để không phải rời bài sang trang Ý tưởng. -->
<script lang="ts">
  import { onMount } from "svelte";
  import { appCommands } from "../../bridge/app-commands";
  import { t } from "../../i18n/translate";
  import type { IdeaGetRes } from "../../types/gen/IdeaGetRes";
  import Button from "../../ui/basic/Button.svelte";
  import { ideaLines } from "../../workspace/idea-text";
  import { answered, message } from "../../workspace/idea-writes";

  interface Props {
    ideaId: string;
    // Đổi sau mỗi lượt ghi: đọc lại.
    version: number;
    // Vừa mở bằng một lượt bấm: nút đã bấm không còn, nên nhận focus. Cột dựng lại lúc đổi tab thì không lấy.
    takeFocus: () => boolean;
    onback: () => void;
    onfull: () => void;
  }

  let { ideaId, version, takeFocus, onback, onfull }: Props = $props();

  const api = appCommands();
  let data = $state.raw<IdeaGetRes>();
  let problem = $state("");
  let reads = 0;
  let root: HTMLElement;
  const lines = $derived(data && ideaLines(data.idea));

  $effect(() => {
    void version;
    void read(ideaId);
  });
  onMount(() => {
    if (takeFocus()) root.querySelector<HTMLElement>("button")?.focus();
    return () => {
      reads += 1;
    };
  });

  async function read(idea_id: string): Promise<void> {
    const current = ++reads;
    try {
      const found = await answered(api.ideaGet({ idea_id }));
      if (current !== reads) return;
      data = found;
      problem = "";
    } catch (cause) {
      if (current === reads) problem = message(cause);
    }
  }
</script>

<article bind:this={root} data-idea-reader aria-busy={!data && !problem}>
  <div><Button label={t("idea_capture.reader.back")} onclick={onback} /></div>
  {#if problem}
    <div role="alert">
      {problem}
      <Button
        label={t("idea_capture.live.retry")}
        onclick={() => void read(ideaId)}
      />
    </div>
  {/if}
  {#if data && lines}
    <h3>{lines.title}</h3>
    <small>
      {[
        t(
          data.idea.archived
            ? "ideas.lifecycle.archived"
            : `idea_capture.lifecycle.${data.idea.lifecycle_code}`,
        ),
        ...data.tags.map((tag) => tag.name),
      ].join(" · ")}
    </small>
    {#if lines.rest}<p>{lines.rest}</p>{/if}
    <div>
      <Button label={t("idea_capture.live.open_full")} onclick={onfull} />
    </div>
  {/if}
</article>

<style>
  article {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
    min-inline-size: 0;
    overflow-wrap: anywhere;
  }

  h3,
  p {
    margin: 0;
    font-size: var(--font-size-body);
    line-height: var(--line-height-body);
  }

  h3 {
    font-weight: var(--font-weight-strong);
  }

  p {
    white-space: pre-wrap;
  }

  small {
    color: var(--color-text-muted);
    font-size: var(--font-size-label);
    line-height: var(--line-height-label);
  }
</style>
