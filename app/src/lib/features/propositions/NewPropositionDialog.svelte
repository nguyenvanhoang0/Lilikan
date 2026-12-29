<!-- Hộp thêm mệnh đề ba tầng (phiếu P-E21; F27 ở A8 mục 4): câu hỏi và đáp án phải điền, chỗ bắt đầu và người có mặt
     đoán sẵn, hồ sơ và ghi chú tùy chọn. Mẫu câu hỏi ở P-E50. -->
<script lang="ts">
  import { tick, untrack } from "svelte";
  import { t } from "../../i18n/translate";
  import { foldVi } from "../../text/fold-vi";
  import Button from "../../ui/basic/Button.svelte";
  import TextField from "../../ui/basic/TextField.svelte";
  import Dialog from "../../ui/overlay/Dialog.svelte";
  import Dropdown from "../../ui/overlay/Dropdown.svelte";
  import { isComposing } from "../../ui/overlay/keyboard";
  import Picker from "../../ui/overlay/Picker.svelte";
  import {
    peopleGroups,
    placeLabel,
    placeOption,
    placeOptions,
    placeTitle,
  } from "./labels";
  import {
    findDuplicate,
    type Board,
    type PropositionFields,
  } from "./propositions";

  interface Props {
    open: boolean;
    board: Board;
    byChapter: boolean;
    currentSceneId: string;
    oncreate: (fields: PropositionFields) => void;
    onopenexisting: (id: string) => void;
  }

  let {
    open = $bindable(),
    board,
    byChapter,
    currentSceneId,
    oncreate,
    onopenexisting,
  }: Props = $props();

  // Số chỗ kể vẽ ở dải lượt, phần sau gộp thành một dòng.
  const STRIP = 6;

  const id = $props.id();
  const places = untrack(() => placeOptions(board.scenes, byChapter, "first"));

  let form = $state<HTMLElement>();
  let question = $state("");
  let answers = $state<{ text: string; is_final: boolean }[]>([]);
  let typed = $state("");
  let sceneId = $state(
    untrack(() => placeOption(board.scenes, currentSceneId, places)),
  );
  // null: chưa sửa, theo người có mặt ở chỗ bắt đầu.
  let chosen = $state<string[] | null>(null);
  let subjects = $state<string[]>([]);
  let noteOpen = $state(false);
  let note = $state("");

  const scene = $derived(
    board.scenes.find(({ scene_id }) => scene_id === sceneId),
  );
  // Timeline tắt thì tính người có mặt ở mọi cảnh của Chương.
  const present = $derived([
    ...new Set(
      byChapter
        ? board.scenes
            .filter(({ chapter_no }) => chapter_no === scene?.chapter_no)
            .flatMap((item) => item.present)
        : scene?.present,
    ),
  ]);
  const people = $derived(chosen ?? present);
  const duplicate = $derived(findDuplicate(board.propositions, question));
  const pending = $derived(typed.trim());
  const pendingError = $derived(answerError(pending));
  const ready = $derived(
    question.trim() !== "" &&
      !duplicate &&
      !pendingError &&
      (answers.length > 0 || pending !== ""),
  );
  const strip = $derived(
    places.slice(places.findIndex(({ value }) => value === sceneId)),
  );
  const profiles = $derived([
    {
      title: t("propositions.add.subjects"),
      options: board.profiles.map((profile) => ({
        value: profile.id,
        label: profile.name,
        description: profile.note,
      })),
    },
  ]);
  // Hồ sơ đã thành đáp án thì đánh dấu; bấm lại để bỏ.
  const wikiAnswers = $derived(
    board.profiles
      .filter(({ name }) => answers.some(({ text }) => text === name))
      .map((profile) => profile.id),
  );
  const missing = $derived(
    question.trim() === ""
      ? t("propositions.add.missing_question")
      : answers.length === 0 && pending === ""
        ? t("propositions.add.missing_answer")
        : "",
  );

  // Con trỏ đặt sẵn ở câu hỏi; hộp vừa mở đưa focus vào nút × trước.
  $effect(() => {
    if (open) form?.querySelector("input")?.focus();
  });

  // «Chưa rõ» là trạng thái luôn có, lõi không nhận làm đáp án.
  function answerError(text: string): string {
    if (foldVi(text) === foldVi("chưa rõ")) {
      return t("propositions.add.answer_reserved");
    }
    const key = text.toLowerCase();
    return answers.some((item) => item.text.toLowerCase() === key)
      ? t("propositions.add.answer_dup")
      : "";
  }

  function addTyped(): void {
    if (pending === "" || pendingError) return;
    answers = [...answers, { text: pending, is_final: false }];
    typed = "";
  }

  function pickWiki(ids: string[]): void {
    const names = new Set(
      board.profiles
        .filter(({ id: profile }) => ids.includes(profile))
        .map(({ name }) => name),
    );
    const every = new Set(board.profiles.map(({ name }) => name));
    const kept = answers.filter(
      ({ text }) => !every.has(text) || names.has(text),
    );
    const added = [...names]
      .filter((name) => !kept.some(({ text }) => text === name))
      .map((text) => ({ text, is_final: false }));
    answers = [...kept, ...added];
  }

  // Chip biến mất cùng nút ×, nên đưa focus về ô gõ đáp án.
  async function removeAnswer(text: string): Promise<void> {
    answers = answers.filter((item) => item.text !== text);
    await tick();
    form?.querySelector<HTMLElement>("[data-answer-input]")?.focus();
  }

  // Enter ở ô đáp án còn chữ thì thêm đáp án, còn lại là gửi;
  // khi đang ghép chữ thì Enter thuộc bộ gõ.
  function onkeydown(event: KeyboardEvent): void {
    const target = event.target as HTMLElement;
    if (event.key !== "Enter" || !target.closest("[data-enter]")) return;
    event.preventDefault();
    if (isComposing(event)) return;
    if (target.matches("[data-answer-input]") && pending !== "") addTyped();
    else submit();
  }

  function submit(): void {
    if (!ready) return;
    // Đáp án gõ dở mà chưa Enter vẫn được giữ.
    addTyped();
    oncreate({
      question: question.trim(),
      answers: $state.snapshot(answers),
      start_scene_id: sceneId,
      participants: [...people],
      subjects: [...subjects],
      note: note.trim() || null,
    });
  }
</script>

<Dialog bind:open title={t("propositions.add.title")} size="impact">
  <!-- svelte-ignore a11y_no_static_element_interactions -->
  <div class="form" bind:this={form} {onkeydown}>
    <div class="strip" role="group" aria-label={t("propositions.add.strip")}>
      <b>{t("propositions.add.strip")}</b>
      <ol data-strip>
        {#each strip.slice(0, STRIP) as place, index (place.value)}
          {@const at = board.scenes.find(
            ({ scene_id }) => scene_id === place.value,
          )}
          <li class:first={index === 0} title={at && placeTitle(at, byChapter)}>
            <span>{placeLabel(at ?? null, byChapter)}</span>
            <small>
              {t(
                index === 0
                  ? "propositions.add.strip_first"
                  : "propositions.add.strip_later",
              )}
            </small>
          </li>
        {/each}
      </ol>
      {#if strip.length > STRIP}
        <small>
          {t("propositions.add.strip_more", { count: strip.length - STRIP })}
        </small>
      {/if}
      <small>{t("propositions.add.strip_hint")}</small>
    </div>
    <div class="fields">
      <section>
        <h3><i>1</i>{t("propositions.add.required")}</h3>
        <div class="full" data-enter>
          <TextField
            label={t("propositions.add.question")}
            bind:value={question}
            required
            error={duplicate &&
              t("propositions.add.duplicate", { question: duplicate.question })}
          />
        </div>
        {#if duplicate}
          <Button
            label={t("propositions.add.open_duplicate")}
            onclick={() => onopenexisting(duplicate.proposition_id)}
          />
        {/if}
        <div class="answers">
          <span class="label">{t("propositions.add.answers")}</span>
          <ul data-answers>
            {#each answers as answer (answer.text)}
              <li class:final={answer.is_final}>
                <button
                  type="button"
                  role="checkbox"
                  aria-checked={answer.is_final}
                  aria-label={t("propositions.add.final", {
                    answer: answer.text,
                  })}
                  title={t("propositions.add.final", { answer: answer.text })}
                  onclick={() =>
                    (answers = answers.map((item) =>
                      item.text === answer.text
                        ? { ...item, is_final: !item.is_final }
                        : item,
                    ))}
                >
                  <span class="box" aria-hidden="true">
                    {answer.is_final ? t("propositions.sign.known") : ""}
                  </span>
                </button>
                <span>{answer.text}</span>
                <button
                  type="button"
                  aria-label={t("propositions.add.answer_remove", {
                    answer: answer.text,
                  })}
                  onclick={() => void removeAnswer(answer.text)}
                >
                  <svg viewBox="0 0 24 24" aria-hidden="true">
                    <path d="M6 6l12 12M18 6 6 18" />
                  </svg>
                </button>
              </li>
            {/each}
            <li class="unknown">{t("propositions.verdict.unknown")}</li>
          </ul>
          <div class="line">
            <input
              id={`${id}-answer`}
              data-answer-input
              data-enter
              type="text"
              aria-label={t("propositions.add.answer")}
              placeholder={t("propositions.add.answer")}
              aria-invalid={pendingError !== ""}
              aria-describedby={`${id}-answer-hint`}
              bind:value={typed}
            />
            <Picker
              label={t("propositions.add.from_wiki")}
              unit={t("propositions.add.unit_profile")}
              groups={profiles}
              multiple
              value={wikiAnswers}
              onchange={pickWiki}
            />
          </div>
          <p
            id={`${id}-answer-hint`}
            class:error={pendingError !== ""}
            role="status"
          >
            {pendingError || t("propositions.add.answer_hint")}
          </p>
        </div>
      </section>
      <section>
        <h3><i>2</i>{t("propositions.add.guessed")}</h3>
        <Dropdown
          label={t(
            byChapter
              ? "propositions.add.start_chapter"
              : "propositions.add.start",
          )}
          options={places}
          bind:value={sceneId}
        />
        <Picker
          label={t("propositions.add.people")}
          unit={t("propositions.add.unit_people")}
          groups={peopleGroups(board, scene, false)}
          multiple
          value={people}
          onchange={(value: string[]) => (chosen = value)}
        />
        <p>{t("propositions.add.people_hint")}</p>
      </section>
      <section>
        <h3><i>3</i>{t("propositions.add.optional")}</h3>
        <Picker
          label={t("propositions.add.subjects")}
          unit={t("propositions.add.unit_profile")}
          groups={profiles}
          multiple
          bind:value={subjects}
        />
        {#if noteOpen}
          <label for={`${id}-note`}>{t("propositions.add.note")}</label>
          <textarea id={`${id}-note`} rows="3" bind:value={note}></textarea>
        {:else}
          <Button
            label={t("propositions.add.note")}
            onclick={async () => {
              noteOpen = true;
              await tick();
              form?.querySelector<HTMLElement>("textarea")?.focus();
            }}
          />
        {/if}
      </section>
      <p role="status" data-missing>{missing}</p>
    </div>
  </div>
  {#snippet footer()}
    <Button
      label={t("propositions.add.cancel")}
      onclick={() => (open = false)}
    />
    <Button
      label={t("propositions.add.create")}
      variant="primary"
      disabled={!ready}
      onclick={submit}
    />
  {/snippet}
</Dialog>

<style>
  .form {
    display: grid;
    grid-template-columns: calc(var(--space-7) * 2.5) minmax(0, 1fr);
    gap: var(--space-4);
  }

  .strip,
  .fields,
  section,
  .answers {
    display: flex;
    flex-direction: column;
    align-items: stretch;
    gap: var(--space-2);
    min-inline-size: 0;
  }

  .fields {
    gap: var(--space-4);
  }

  section {
    align-items: flex-start;
  }

  .full,
  .answers {
    inline-size: 100%;
  }

  .strip {
    font-size: var(--font-size-label);
    line-height: var(--line-height-label);
  }

  ol,
  ul {
    display: flex;
    margin: 0;
    padding: 0;
    list-style: none;
  }

  ol {
    flex-direction: column;
    gap: var(--space-1);
  }

  ol li {
    display: flex;
    flex-direction: column;
    padding: var(--space-1) var(--space-2);
    border: var(--border-width) dashed var(--color-text-muted);
    border-radius: var(--radius-control);
  }

  ol li.first {
    border-style: solid;
    border-color: var(--color-accent);
  }

  small,
  p {
    margin: 0;
    color: var(--color-text-muted);
    font-size: var(--font-size-label);
    line-height: var(--line-height-label);
  }

  p:empty {
    display: none;
  }

  p.error {
    color: var(--color-error);
  }

  h3 {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    margin: 0;
    font-size: var(--font-size-secondary);
    font-weight: var(--font-weight-strong);
    line-height: var(--line-height-secondary);
  }

  h3 i {
    display: grid;
    place-items: center;
    inline-size: var(--space-5);
    block-size: var(--space-5);
    border-radius: var(--radius-pill);
    background: var(--color-selected);
    font-style: normal;
  }

  label,
  .label {
    font-size: var(--font-size-secondary);
    font-weight: var(--font-weight-medium);
    line-height: var(--line-height-secondary);
  }

  ul {
    flex-wrap: wrap;
    gap: var(--space-1);
  }

  ul li {
    display: inline-flex;
    align-items: center;
    max-inline-size: 100%;
    border: var(--border-width) solid var(--color-line);
    border-radius: var(--radius-control);
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
    overflow-wrap: anywhere;
  }

  ul li.final {
    border-color: var(--color-accent);
    background: var(--color-selected);
  }

  ul li.unknown {
    padding: var(--space-1) var(--space-2);
    border-style: dashed;
    color: var(--color-text-muted);
  }

  ul button {
    display: grid;
    flex: none;
    place-items: center;
    inline-size: calc(var(--space-6) - var(--space-1));
    block-size: calc(var(--space-6) - var(--space-1));
    padding: 0;
    border: 0;
    border-radius: var(--radius-control);
    background: transparent;
    color: var(--color-text);
    cursor: pointer;
  }

  .box {
    display: grid;
    place-items: center;
    box-sizing: border-box;
    inline-size: var(--space-4);
    block-size: var(--space-4);
    border: var(--border-width) solid var(--color-text-muted);
    border-radius: var(--space-1);
    font-size: var(--font-size-label);
    line-height: 1;
  }

  .line {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-2);
  }

  input,
  textarea {
    box-sizing: border-box;
    padding: var(--space-1) var(--space-3);
    border: var(--border-width) solid var(--color-text-muted);
    border-radius: var(--radius-control);
    background: var(--color-paper);
    color: var(--color-text);
    font: inherit;
  }

  input {
    flex: 1;
    min-inline-size: calc(var(--space-7) * 3);
    min-block-size: var(--control-height);
  }

  textarea {
    inline-size: 100%;
    resize: vertical;
  }

  :is(input, textarea, ul button):focus-visible {
    outline: var(--focus-ring-width) solid var(--color-focus);
  }

  svg {
    inline-size: var(--space-3);
    block-size: var(--space-3);
    fill: none;
    stroke: currentColor;
    stroke-width: 2;
    stroke-linecap: round;
  }
</style>
