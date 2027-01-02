<!-- Các đáp án của một mệnh đề (phiếu P-E21, P-E42, P-F34): chọn đáp án cuối bằng ô vuông như hộp tạo, thêm, sửa chữ, bỏ. -->
<script lang="ts">
  import { tick } from "svelte";
  import { t } from "../../i18n/translate";
  import { foldVi } from "../../text/fold-vi";
  import Button from "../../ui/basic/Button.svelte";
  import { isComposing } from "../../ui/overlay/keyboard";
  import Picker from "../../ui/overlay/Picker.svelte";
  import { message } from "../../workspace/idea-writes";
  import { askAboutForm, retyped } from "../../workspace/pending-form.svelte";
  import { answerText } from "./labels";
  import {
    answerKey,
    type Answer,
    type AnswerSource,
    type Board,
    type LiveActions,
    type PropositionView,
  } from "./propositions";

  interface Props {
    board: Board;
    proposition: PropositionView;
    writable: boolean;
    onsetfinal: (answerId: string, final: boolean) => void;
    actions?: LiveActions;
  }

  let { board, proposition, writable, onsetfinal, actions }: Props = $props();

  const uid = $props.id();
  const NEW = "new";

  let root = $state<HTMLElement>();
  // ID đáp án đang sửa, `new` là ô đáp án mới, trống là không mở ô nào.
  let editing = $state("");
  let initial = $state("");
  let text = $state("");
  let sending = $state(false);
  let failure = $state("");

  const id = $derived(proposition.proposition_id);
  const { answers } = $derived(proposition);
  const problem = $derived.by(() => {
    if (editing === "") return "";
    const typed = text.trim();
    if (foldVi(typed) === foldVi("chưa rõ"))
      return t("propositions.add.answer_reserved");
    return editing !== NEW && sameAs(typed, editing)
      ? t("propositions.add.answer_dup")
      : "";
  });
  const profiles = $derived([
    {
      title: t("propositions.add.subjects"),
      options: board.profiles.map(({ id: value, name, note }) => ({
        value,
        label: name,
        description: note,
      })),
    },
  ]);
  // Hồ sơ đã đổi tên sau khi thành đáp án; app không tự đổi chữ.
  const renamed = $derived(
    actions
      ? answers.flatMap((answer) => {
          const name = board.profiles.find(
            (profile) => profile.id === answer.profile_id,
          )?.name;
          return name !== undefined && name !== answer.text
            ? [{ answer, name }]
            : [];
        })
      : [],
  );

  askAboutForm({
    open: () => editing !== "" && writable,
    dirty: () => retyped(text, initial),
    sending: () => sending,
    discard: () => (editing = ""),
  });

  function sameAs(name: string, except = ""): Answer | undefined {
    return answers.find(
      (answer) =>
        answer.answer_id !== except &&
        answerKey(answer.text) === answerKey(name),
    );
  }

  async function start(target: string, value = ""): Promise<void> {
    if (sending) return;
    editing = target;
    initial = value;
    text = value;
    failure = "";
    await tick();
    root?.querySelector<HTMLElement>("[data-new-answer]")?.focus();
  }

  async function stop(focus = "[data-add-answer] button"): Promise<void> {
    editing = "";
    failure = "";
    await tick();
    root?.querySelector<HTMLElement>(focus)?.focus();
  }

  const chip = (answerId: string, part = "[role=checkbox]") =>
    `[data-answer="${CSS.escape(answerId)}"] ${part}`;

  async function run(
    write: () => Promise<void>,
    focus: string,
  ): Promise<boolean> {
    if (sending) return false;
    sending = true;
    failure = "";
    try {
      await write();
    } catch (cause) {
      failure = message(cause);
      return false;
    } finally {
      sending = false;
    }
    await stop(focus);
    return true;
  }

  // Trùng thì không thêm lần hai, chỉ tới đáp án đã có.
  async function add(source: AnswerSource): Promise<void> {
    if (!actions) return;
    const name = "text" in source ? source.text : source.name;
    const same =
      ("text" in source
        ? undefined
        : answers.find(({ profile_id }) => profile_id === source.profile_id)) ??
      sameAs(name);
    if (same) {
      await stop(chip(same.answer_id));
      notice = t("propositions.answers.exists", { answer: same.text });
      return;
    }
    await run(() => actions.addAnswer(id, source), "[data-add-answer] button");
  }
  let notice = $state("");

  async function save(): Promise<void> {
    const typed = text.trim();
    if (typed === "" || problem || !actions) return;
    notice = "";
    if (editing === NEW) return add({ text: typed });
    const target = editing;
    const back = chip(target, "[data-revise]");
    if (!retyped(text, initial)) return stop(back);
    await run(() => actions.reviseAnswer(id, target, typed), back);
  }

  function onkeydown(event: KeyboardEvent): void {
    if (isComposing(event)) return;
    if (event.key === "Enter") {
      event.preventDefault();
      void save();
    } else if (event.key === "Escape") {
      event.preventDefault();
      event.stopPropagation();
      // Còn chữ đã sửa thì ở lại ô.
      if (!sending && !retyped(text, initial))
        void stop(editing === NEW ? undefined : chip(editing, "[data-revise]"));
    }
  }
</script>

{#snippet field(label: string, saveLabel: string)}
  <div class="line">
    <input
      type="text"
      data-new-answer
      aria-label={label}
      aria-invalid={problem !== ""}
      aria-describedby={`${uid}-problem`}
      readonly={sending}
      bind:value={text}
      {onkeydown}
    />
    <Button
      label={saveLabel}
      variant="primary"
      disabled={!writable || text.trim() === "" || problem !== ""}
      busy={sending}
      onclick={() => void save()}
    />
    <Button
      label={t("propositions.answers.add_cancel")}
      disabled={sending}
      onclick={() =>
        void stop(editing === NEW ? undefined : chip(editing, "[data-revise]"))}
    />
  </div>
{/snippet}

<div class="box" bind:this={root}>
  <ul class="answers" aria-label={t("propositions.answers.label")}>
    {#each answers as answer (answer.answer_id)}
      <li data-answer={answer.answer_id} class:final={answer.is_final}>
        <button
          type="button"
          class="choice"
          role="checkbox"
          aria-checked={answer.is_final}
          aria-label={t("propositions.add.final", { answer: answer.text })}
          title={t("propositions.add.final", { answer: answer.text })}
          disabled={!writable ||
            !proposition.final_choices.includes(answer.answer_id)}
          onclick={() => onsetfinal(answer.answer_id, !answer.is_final)}
        >
          <span class="mark" aria-hidden="true">
            {answer.is_final ? t("propositions.sign.known") : ""}
          </span>
          <span>{answer.text}</span>
        </button>
        {#if actions}
          <button
            type="button"
            data-revise
            aria-label={t("propositions.answers.revise_name", {
              answer: answer.text,
            })}
            title={t("propositions.answers.revise")}
            disabled={!writable || sending}
            onclick={() => void start(answer.answer_id, answer.text)}
          >
            <svg viewBox="0 0 24 24" aria-hidden="true">
              <path d="M4 20h4L19 9l-4-4L4 16v4z" />
            </svg>
          </button>
          <button
            type="button"
            aria-label={t("propositions.answers.remove", {
              answer: answer.text,
            })}
            disabled={!writable}
            onclick={() => actions.removeAnswer(id, answer.answer_id)}
          >
            <svg viewBox="0 0 24 24" aria-hidden="true">
              <path d="M6 6l12 12M18 6 6 18" />
            </svg>
          </button>
        {/if}
      </li>
    {:else}
      <li class="plain" data-no-answer>{t("propositions.answers.none")}</li>
    {/each}
    <li class="plain">{answerText(proposition, "unknown")}</li>
    {#if actions && editing === ""}
      <li class="bare" data-add-answer>
        <Button
          label={t("propositions.answers.add")}
          disabled={!writable}
          onclick={() => void start(NEW)}
        />
      </li>
    {/if}
  </ul>
  {#if editing === NEW}
    {@render field(
      t("propositions.add.answer"),
      t("propositions.answers.add_save"),
    )}
    <Picker
      label={t("propositions.add.from_wiki")}
      unit={t("propositions.add.unit_profile")}
      groups={profiles}
      disabled={!writable || sending}
      value=""
      onchange={(profile: string) => {
        const name = board.profiles.find((item) => item.id === profile)?.name;
        notice = "";
        if (name !== undefined) void add({ profile_id: profile, name });
      }}
    />
  {:else if editing !== ""}
    {@render field(
      t("propositions.answers.revise"),
      t("propositions.answers.revise_save"),
    )}
    <p>{t("propositions.answers.revise_hint")}</p>
  {/if}
  <p id={`${uid}-problem`} role="status" data-answer-notice>
    {problem || notice}
  </p>
  {#if failure}<p class="failure" role="alert">{failure}</p>{/if}
  {#each renamed as { answer, name } (answer.answer_id)}
    <p data-renamed>
      <span>
        {t("propositions.answers.renamed", { answer: answer.text, name })}
      </span>
      <span aria-hidden="true">·</span>
      <Button
        label={t("propositions.answers.follow")}
        disabled={!writable || sending}
        onclick={() =>
          actions &&
          void run(
            () => actions.reviseAnswer(id, answer.answer_id, name),
            chip(answer.answer_id),
          )}
      />
    </p>
  {/each}
</div>

<style>
  .box {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: var(--space-2);
  }

  .answers,
  .line,
  [data-renamed] {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-2);
  }

  .answers {
    margin: 0;
    padding: 0;
    list-style: none;
  }

  li {
    display: inline-flex;
    align-items: center;
    max-inline-size: 100%;
    border: var(--border-width) solid var(--color-line);
    border-radius: var(--radius-pill);
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
  }

  li.plain {
    padding: calc(var(--space-1) / 2) var(--space-2);
  }

  li.bare {
    border: 0;
  }

  li.final {
    border-color: var(--color-accent);
    background: var(--color-selected);
  }

  li button {
    display: inline-grid;
    flex: none;
    place-items: center;
    inline-size: var(--space-5);
    block-size: var(--space-5);
    padding: 0;
    border: 0;
    border-radius: var(--radius-control);
    background: transparent;
    color: var(--color-text-muted);
    cursor: pointer;
  }

  li button:disabled {
    opacity: 0.45;
    cursor: default;
  }

  li .choice {
    display: inline-flex;
    flex: 0 1 auto;
    gap: var(--space-2);
    inline-size: auto;
    min-inline-size: 0;
    min-block-size: var(--space-5);
    block-size: auto;
    padding: calc(var(--space-1) / 2) var(--space-2);
    color: var(--color-text);
    font: inherit;
    text-align: start;
    overflow-wrap: anywhere;
  }

  /* Như ô đáp án cuối ở hộp tạo. */
  .mark {
    display: grid;
    flex: none;
    place-items: center;
    box-sizing: border-box;
    inline-size: var(--space-4);
    block-size: var(--space-4);
    border: var(--border-width) solid var(--color-text-muted);
    border-radius: var(--space-1);
    font-size: var(--font-size-label);
    line-height: 1;
  }

  svg {
    inline-size: var(--space-3);
    block-size: var(--space-3);
    fill: none;
    stroke: currentColor;
    stroke-width: 1.8;
    stroke-linecap: round;
    stroke-linejoin: round;
  }

  [type="text"] {
    min-block-size: var(--control-height);
    padding: 0 var(--space-2);
    border: var(--border-width) solid var(--color-control-line);
    border-radius: var(--radius-control);
    background: var(--color-paper);
    color: var(--color-text);
    font: inherit;
  }

  :is(button, input):focus-visible {
    outline: var(--focus-ring-width) solid var(--color-focus);
    outline-offset: var(--border-width);
  }

  p {
    margin: 0;
    color: var(--color-text-muted);
    font-size: var(--font-size-label);
    line-height: var(--line-height-label);
  }

  p:empty {
    display: none;
  }

  .failure {
    color: var(--color-error-text);
  }
</style>
