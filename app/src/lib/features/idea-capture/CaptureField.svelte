<!--
  Ô ghi ý trên kho thật (phiếu P-E29): `QuickIdea` với dòng «Gắn vào …», lỗi kèm Thử lại. Chữ nằm ở `capture`, ngoài
  thành phần, nên đóng ô hay đổi màn không mất.
-->
<script lang="ts">
  import { onMount, tick } from "svelte";
  import { t } from "../../i18n/translate";
  import Button from "../../ui/basic/Button.svelte";
  import Checkbox from "../../ui/basic/Checkbox.svelte";
  import type {
    Captured,
    IdeaCapture,
  } from "../../workspace/idea-capture.svelte";
  import type { WritingCapturePlace } from "./place";
  import QuickIdea from "./QuickIdea.svelte";

  interface Props {
    capture: IdeaCapture;
    place: WritingCapturePlace | undefined;
    disabled?: boolean;
    onsaved: (captured: Captured) => void;
    // Phần gắn vừa thử lại xong.
    onlinked?: () => void;
    // Esc. Thiếu thì Esc chỉ xóa chữ đang gõ.
    oncancel?: () => void;
  }

  let {
    capture,
    place,
    disabled = false,
    onsaved,
    onlinked,
    oncancel,
  }: Props = $props();

  let field = $state<{ focus: () => void }>();

  $effect(() => capture.aim(place));

  onMount(() => {
    capture.visible += 1;
    return () => {
      capture.visible -= 1;
    };
  });

  export function focus(): void {
    field?.focus();
  }

  async function save(): Promise<void> {
    if (capture.sending) return;
    capture.aim(place);
    const captured = await capture.save();
    if (captured) onsaved(captured);
  }

  async function retry(): Promise<void> {
    field?.focus();
    if (capture.text.trim() !== "" || capture.unlinked.length === 0) {
      await save();
      return;
    }
    const linked = await capture.retryLinks();
    await tick();
    if (linked) onlinked?.();
  }
</script>

<div class="capture" data-capture>
  <QuickIdea
    bind:this={field}
    bind:value={() => capture.text, (value) => capture.input(value)}
    {disabled}
    readonly={capture.sending}
    busy={false}
    onsave={() => {
      void save();
      return "pending";
    }}
    oncancel={() => {
      if (capture.cancel()) oncancel?.();
    }}
    cancelable={oncancel !== undefined}
  />
  {#if capture.error || capture.unlinked.length > 0}
    <div class="problem" role="alert">
      <span>
        {#if capture.unlinked.length > 0}{t("workspace.idea.unlinked")}{/if}
        {capture.error}
      </span>
      <Button
        label={t("idea_capture.live.retry")}
        disabled={disabled || capture.sending}
        onclick={() => void retry()}
      />
    </div>
  {/if}
  {#if place}
    <div class="link" data-capture-link>
      <Checkbox
        label={t("idea_capture.live.attach_to", { target: place.target.label })}
        checked={capture.link}
        disabled={disabled || capture.sending}
        onchange={(checked: boolean) => (capture.link = checked)}
      />
      <small>{t("idea_capture.use.reference")}</small>
    </div>
  {/if}
</div>

<style>
  .capture {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
  }

  .link,
  .problem {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-2);
    font-family: var(--font-ui);
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
    overflow-wrap: anywhere;
  }

  .problem {
    color: var(--color-error);
  }

  small {
    color: var(--color-text-muted);
    font-size: var(--font-size-label);
    line-height: var(--line-height-label);
  }
</style>
