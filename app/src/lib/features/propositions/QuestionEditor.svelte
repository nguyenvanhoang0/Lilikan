<!-- Câu hỏi của mệnh đề ở trang chi tiết, kèm bút sửa (phiếu P-F34, hàng 3). Trùng câu khác hay lưu lỗi thì chữ còn nguyên. -->
<script lang="ts">
  import { tick } from "svelte";
  import { t } from "../../i18n/translate";
  import Button from "../../ui/basic/Button.svelte";
  import TextField from "../../ui/basic/TextField.svelte";
  import { isComposing } from "../../ui/overlay/keyboard";
  import { message } from "../../workspace/idea-writes";
  import { askAboutForm, retyped } from "../../workspace/pending-form.svelte";
  import {
    DuplicateQuestion,
    findDuplicate,
    type PropositionView,
  } from "./propositions";

  interface Props {
    proposition: PropositionView;
    // Mọi mệnh đề của Truyện, để báo trùng trước khi gửi.
    others: readonly PropositionView[];
    writable: boolean;
    // Vắng thì chỉ đọc.
    onsave?: (question: string) => Promise<void>;
  }

  let { proposition, others, writable, onsave }: Props = $props();

  let root = $state<HTMLElement>();
  let editing = $state(false);
  let initial = $state("");
  let text = $state("");
  let saving = $state(false);
  let failure = $state("");
  // Câu mà lõi vừa báo trùng, khi danh sách của màn chưa kịp có nó.
  let refused = $state("");

  const duplicate = $derived(
    findDuplicate(
      others.filter(
        ({ proposition_id }) => proposition_id !== proposition.proposition_id,
      ),
      text,
    ) !== undefined ||
      (refused !== "" && refused === text.trim()),
  );

  askAboutForm({
    open: () => editing && writable,
    dirty: () => retyped(text, initial),
    sending: () => saving,
    discard: () => (editing = false),
  });

  async function start(): Promise<void> {
    initial = proposition.question;
    text = initial;
    failure = "";
    refused = "";
    editing = true;
    await tick();
    root?.querySelector("input")?.focus();
  }

  async function stop(): Promise<void> {
    editing = false;
    await tick();
    root?.querySelector<HTMLElement>("[data-edit-question]")?.focus();
  }

  async function save(): Promise<void> {
    const question = text.trim();
    if (saving || !onsave || question === "" || duplicate) return;
    if (!retyped(text, initial)) return stop();
    saving = true;
    failure = "";
    try {
      await onsave(question);
    } catch (cause) {
      if (cause instanceof DuplicateQuestion) refused = question;
      else failure = message(cause);
      return;
    } finally {
      saving = false;
    }
    await stop();
  }

  function onkeydown(event: KeyboardEvent): void {
    if (isComposing(event)) return;
    if (event.key === "Enter" && event.target instanceof HTMLInputElement) {
      event.preventDefault();
      void save();
    } else if (event.key === "Escape") {
      event.preventDefault();
      event.stopPropagation();
      // Còn chữ đã sửa thì ở lại ô, như ô ghi chú (HD-567).
      if (!saving && !retyped(text, initial)) void stop();
    }
  }
</script>

<div class="box" data-question bind:this={root}>
  <div class="line">
    <h1 tabindex="-1">{proposition.question}</h1>
    {#if onsave && !editing}
      <button
        type="button"
        data-edit-question
        aria-label={t("propositions.question.edit")}
        title={t("propositions.question.edit")}
        disabled={!writable}
        onclick={() => void start()}
      >
        <svg viewBox="0 0 24 24" aria-hidden="true">
          <path d="M4 20h4L19 9l-4-4L4 16v4zM13.5 6.5l4 4" />
        </svg>
      </button>
    {/if}
  </div>
  {#if editing}
    <!-- svelte-ignore a11y_no_static_element_interactions -->
    <div class="form" {onkeydown}>
      <TextField
        label={t("propositions.add.question")}
        bind:value={text}
        disabled={saving}
        error={duplicate ? t("propositions.question.duplicate") : undefined}
      />
      {#if failure}<p class="failure" role="alert">{failure}</p>{/if}
      <div class="line">
        <Button
          label={t("propositions.question.save")}
          variant="primary"
          disabled={!writable || text.trim() === "" || duplicate}
          busy={saving}
          onclick={() => void save()}
        />
        <Button
          label={t("propositions.note.cancel")}
          disabled={saving}
          onclick={() => void stop()}
        />
      </div>
    </div>
  {/if}
</div>

<style>
  .box,
  .form {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
  }

  .line {
    display: flex;
    align-items: flex-start;
    gap: var(--space-2);
  }

  /* `.md-ch h3`: 19 px, đậm. */
  h1 {
    margin: 0;
    font-size: calc(var(--font-size-heading) * 1.25);
    font-weight: var(--font-weight-strong);
    line-height: 1.35;
    overflow-wrap: anywhere;
  }

  p {
    margin: 0;
  }

  .failure {
    color: var(--color-error-text);
  }

  button {
    display: grid;
    flex: none;
    place-items: center;
    inline-size: var(--space-6);
    block-size: var(--space-6);
    padding: 0;
    border: 0;
    border-radius: var(--radius-control);
    background: transparent;
    color: var(--color-text-muted);
    cursor: pointer;
  }

  button:disabled {
    opacity: 0.45;
    cursor: default;
  }

  h1:focus-visible,
  button:focus-visible {
    outline: var(--focus-ring-width) solid var(--color-focus);
    outline-offset: var(--border-width);
  }

  svg {
    inline-size: var(--space-4);
    block-size: var(--space-4);
    fill: none;
    stroke: currentColor;
    stroke-width: 1.8;
    stroke-linecap: round;
    stroke-linejoin: round;
  }
</style>
