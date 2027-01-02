<!-- Hộp thêm mệnh đề ba tầng (phiếu P-E21; F27 ở A8 mục 4): câu hỏi và đáp án phải điền, chỗ bắt đầu và người có mặt
     đoán sẵn, hồ sơ, mẫu câu hỏi (P-E50) và ghi chú tùy chọn. -->
<script lang="ts">
  import { tick, untrack } from "svelte";
  import { t } from "../../i18n/translate";
  import { foldVi } from "../../text/fold-vi";
  import Button from "../../ui/basic/Button.svelte";
  import TextField from "../../ui/basic/TextField.svelte";
  import Dialog from "../../ui/overlay/Dialog.svelte";
  import Dropdown from "../../ui/overlay/Dropdown.svelte";
  import { message } from "../../workspace/idea-writes";
  import { askAboutForm } from "../../workspace/pending-form.svelte";
  import { isComposing } from "../../ui/overlay/keyboard";
  import Picker from "../../ui/overlay/Picker.svelte";
  import {
    peopleGroups,
    placeLabel,
    placeOption,
    placeOptions,
    placeTitle,
  } from "./labels";
  import DraftNotice from "./DraftNotice.svelte";
  import SharedProfiles from "./SharedProfiles.svelte";
  import {
    answerKey,
    DuplicateQuestion,
    findDuplicate,
    type Board,
    type CopyProfile,
    type PropositionDraft,
    type PropositionFields,
  } from "./propositions";

  interface Props {
    open: boolean;
    board: Board;
    byChapter: boolean;
    currentSceneId: string;
    // Nháp của lần mở trước.
    draft: PropositionDraft | null;
    // Đóng mà chưa tạo: Esc, × giữ nháp; «Hủy» bỏ. `null` là hộp chưa có gì.
    onkeep: (draft: PropositionDraft | null) => void;
    ondrop: (draft: PropositionDraft | null) => void;
    // Chờ lõi trả lời; lỗi thì hộp ở lại với đủ điều đã nhập.
    oncreate: (fields: PropositionFields) => Promise<void>;
    onopenexisting: (id: string) => void;
    oncopyprofile?: CopyProfile;
  }

  let {
    open = $bindable(),
    board,
    byChapter,
    currentSceneId,
    draft,
    onkeep,
    ondrop,
    oncreate,
    onopenexisting,
    oncopyprofile,
  }: Props = $props();

  // Số chỗ kể vẽ ở dải lượt, phần sau gộp thành một dòng.
  const STRIP = 6;
  // Bốn mẫu đủ dữ liệu trong bảy mẫu của A8 mục 5.
  const TEMPLATES = ["who", "ident", "happen", "free"] as const;
  type Template = Exclude<PropositionDraft["template"], "">;

  const id = $props.id();
  const places = untrack(() => placeOptions(board.scenes, byChapter, "first"));
  // Hồ sơ, chỗ kể đã cất trong lúc hộp đóng thì bỏ khỏi nháp.
  const kept = untrack(() => draft);
  const known = (ids: readonly string[]) =>
    untrack(() =>
      ids.filter((id) => board.profiles.some((profile) => profile.id === id)),
    );

  let form = $state<HTMLElement>();
  let question = $state(kept?.question ?? "");
  let answers = $state<{ text: string; is_final: boolean }[]>(
    kept?.answers.map((answer) => ({ ...answer })) ?? [],
  );
  let typed = $state(kept?.typed ?? "");
  // Chưa chọn thì theo chỗ đoán, vì cảnh có con trỏ có thể tới sau khi hộp đã mở.
  let pickedScene = $state(
    places.find(({ value }) => value === kept?.scene_id)?.value,
  );
  const sceneId = $derived(
    pickedScene ?? placeOption(board.scenes, currentSceneId, places),
  );
  // null: chưa sửa, theo người có mặt ở chỗ bắt đầu.
  let chosen = $state<string[] | null>(
    kept?.participants ? known(kept.participants) : null,
  );
  let subjects = $state<string[]>(known(kept?.subjects ?? []));
  let noteOpen = $state(kept?.note_open ?? false);
  let note = $state(kept?.note ?? "");
  let template = $state<Template | "">(kept?.template ?? "");
  // Nội dung mẫu đã điền, để biết ô nào tác giả đã sửa.
  let filled = $state.raw<PropositionDraft["filled"]>(
    kept?.filled ?? { question: "", answers: [] },
  );
  let asking = $state(kept?.asking ?? false);
  let saving = $state(false);
  let failure = $state("");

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
  // Lõi có thể thấy trùng ở mệnh đề mà danh sách chưa kịp đọc.
  let refused = $state.raw<{ question: string; id: string } | null>(null);
  const duplicate = $derived.by(() => {
    const seen = findDuplicate(board.propositions, question);
    if (seen) return seen;
    return refused?.question === question.trim()
      ? { proposition_id: refused.id, question: refused.question }
      : undefined;
  });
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
      .filter(({ name }) => hasAnswer(answers, name))
      .map((profile) => profile.id),
  );
  const subject = $derived(
    board.profiles.find((profile) => profile.id === subjects[0]),
  );
  const ownQuestion = $derived(
    question.trim() !== "" && question !== filled.question,
  );
  const ownAnswers = $derived(
    pending !== "" ||
      answers.some(({ is_final }) => is_final) ||
      (answers.length > 0 &&
        answers.map(({ text }) => text).join("\n") !==
          filled.answers.join("\n")),
  );
  const missing = $derived(
    question.trim() === ""
      ? t("propositions.add.missing_question")
      : answers.length === 0 && pending === ""
        ? t("propositions.add.missing_answer")
        : "",
  );

  const now = $derived.by<PropositionDraft | null>(() => {
    const empty =
      [question, typed, note].every((text) => text.trim() === "") &&
      answers.length === 0 &&
      subjects.length === 0 &&
      chosen === null &&
      pickedScene === undefined;
    return empty
      ? null
      : {
          question,
          answers: $state.snapshot(answers),
          typed,
          scene_id: pickedScene,
          participants: $state.snapshot(chosen),
          subjects: $state.snapshot(subjects),
          note,
          note_open: noteOpen,
          template,
          filled,
          asking,
        };
  });
  // Mở lại với nháp cũ thì báo, tới khi tác giả bắt đầu lại.
  let resumed = $state(untrack(() => now !== null));

  // Còn điều chưa lưu thì đổi màn hay đóng app phải hỏi.
  askAboutForm({
    open: () => open,
    dirty: () => now !== null,
    sending: () => saving,
    discard: () => (open = false),
  });

  function restart(): void {
    resumed = false;
    question = "";
    answers = [];
    typed = "";
    pickedScene = undefined;
    chosen = null;
    subjects = [];
    note = "";
    noteOpen = false;
    template = "";
    filled = { question: "", answers: [] };
    asking = false;
    form?.querySelector("input")?.focus();
  }

  // Con trỏ đặt sẵn ở câu hỏi; hộp vừa mở đưa focus vào nút × trước.
  $effect(() => {
    if (open) form?.querySelector("input")?.focus();
  });

  function hasAnswer(
    list: readonly { readonly text: string }[],
    name: string,
  ): boolean {
    return list.some(({ text }) => answerKey(text) === answerKey(name));
  }

  function templateContent(kind: Template | "") {
    if (!subject || kind === "" || kind === "free") {
      return { question: "", answers: [] };
    }
    const { id: about, name } = subject;
    const suggestions =
      kind === "happen"
        ? [
            t("propositions.add.template_yes"),
            t("propositions.add.template_no"),
          ]
        : board.people
            .filter((person) => people.includes(person.id))
            .filter((person) => person.id !== about)
            .map((person) => person.name);
    return {
      question: t(`propositions.add.template_question.${kind}`, { name }),
      answers: suggestions.filter(
        (text, index) =>
          suggestions.findIndex(
            (other) => answerKey(other) === answerKey(text),
          ) === index,
      ),
    };
  }

  // Ô tác giả đã gõ chỉ bị thay khi `replace`.
  function fillTemplate(replace: boolean): void {
    const next = templateContent(template);
    const keepQuestion = ownQuestion && !replace;
    const keepAnswers = ownAnswers && !replace;
    if (!keepQuestion) question = next.question;
    if (!keepAnswers) {
      answers = next.answers.map((text) => ({ text, is_final: false }));
      typed = "";
    }
    filled = next;
    asking = false;
  }

  async function pickTemplate(kind: Template | ""): Promise<void> {
    template = kind;
    if (kind !== "" && kind !== "free" && (ownQuestion || ownAnswers)) {
      asking = true;
      return;
    }
    fillTemplate(false);
    if (kind !== "free") return;
    // Menu vừa đóng trả focus về nút của nó trước.
    await tick();
    form?.querySelector("input")?.focus();
  }

  // Đổi hồ sơ hay người có mặt thì phần mẫu đã điền mà chưa ai sửa đổi theo.
  function refreshTemplate(): void {
    if (!subject) template = "";
    if (!asking || !subject) fillTemplate(false);
  }

  async function answerAsk(replace: boolean): Promise<void> {
    fillTemplate(replace);
    await tick();
    form?.querySelector<HTMLElement>("[data-template] button")?.focus();
  }

  // «Chưa rõ» là trạng thái luôn có, lõi không nhận làm đáp án.
  function answerError(text: string): string {
    if (foldVi(text) === foldVi("chưa rõ")) {
      return t("propositions.add.answer_reserved");
    }
    return hasAnswer(answers, text) ? t("propositions.add.answer_dup") : "";
  }

  function addTyped(): void {
    if (pending === "" || pendingError) return;
    answers = [...answers, { text: pending, is_final: false }];
    typed = "";
  }

  function pickWiki(ids: string[]): void {
    // Hồ sơ trùng tên là một đáp án, nên bấm hồ sơ nào trong số đó cũng tính cho cả tên.
    const before = new Set(wikiAnswers);
    const toggled = new Set(
      board.profiles
        .filter(
          ({ id: profile }) => before.has(profile) !== ids.includes(profile),
        )
        .map(({ name }) => answerKey(name)),
    );
    const kept = answers.filter(({ text }) => !toggled.has(answerKey(text)));
    const added = board.profiles
      .filter(
        ({ id: profile }) => ids.includes(profile) && !before.has(profile),
      )
      .map(({ name }) => ({ text: name, is_final: false }));
    answers = [...kept, ...added];
    // Chữ đang gõ dở trùng tên vừa chọn thì đã thành đáp án.
    if (hasAnswer(added, pending)) typed = "";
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
    else void submit();
  }

  async function submit(): Promise<void> {
    if (!ready || saving) return;
    // Đáp án gõ dở mà chưa Enter vẫn được giữ.
    addTyped();
    const fields = {
      question: question.trim(),
      answers: $state.snapshot(answers),
      start_scene_id: sceneId,
      participants: [...people],
      subjects: [...subjects],
      note: note.trim() || null,
    };
    saving = true;
    failure = "";
    try {
      await oncreate(fields);
    } catch (cause) {
      if (cause instanceof DuplicateQuestion)
        refused = { question: fields.question, id: cause.proposition_id };
      else failure = message(cause);
    } finally {
      saving = false;
    }
  }
</script>

<Dialog
  bind:open
  title={t("propositions.add.title")}
  size="impact"
  busy={saving}
  oncancel={() => onkeep(now)}
>
  {#if resumed}
    <!-- Ngoài lưới hai cột của hộp. -->
    <div class="notice"><DraftNotice onrestart={restart} /></div>
  {/if}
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
            onclick={() => {
              onkeep(now);
              onopenexisting(duplicate.proposition_id);
            }}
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
          value={sceneId}
          onchange={(value: string) => {
            pickedScene = value;
            refreshTemplate();
          }}
        />
        <Picker
          label={t("propositions.add.people")}
          unit={t("propositions.add.unit_people")}
          groups={peopleGroups(board, scene, false)}
          multiple
          value={people}
          onchange={(value: string[]) => {
            chosen = value;
            refreshTemplate();
          }}
        />
        <p>{t("propositions.add.people_hint")}</p>
        {#if oncopyprofile}
          <SharedProfiles
            profiles={board.shared_people ?? []}
            oncopy={oncopyprofile}
            oncopied={(person: string) => (chosen = [...people, person])}
          />
        {/if}
      </section>
      <section>
        <h3><i>3</i>{t("propositions.add.optional")}</h3>
        <Picker
          label={t("propositions.add.subjects")}
          unit={t("propositions.add.unit_profile")}
          groups={profiles}
          multiple
          value={subjects}
          onchange={(value: string[]) => {
            subjects = value;
            refreshTemplate();
          }}
        />
        {#if oncopyprofile}
          <SharedProfiles
            profiles={board.shared ?? []}
            oncopy={oncopyprofile}
            oncopied={(profile: string) => {
              subjects = [...subjects, profile];
              refreshTemplate();
            }}
          />
        {/if}
        <div data-template>
          <Dropdown
            label={t("propositions.add.template")}
            options={[
              { value: "", label: t("propositions.add.template_none") },
              ...TEMPLATES.map((kind) => ({
                value: kind,
                label: t(`propositions.add.template.${kind}`),
              })),
            ]}
            value={template}
            disabled={!subject}
            onchange={(value: string) =>
              void pickTemplate(value as Template | "")}
          />
        </div>
        <p data-template-hint>
          {subject
            ? t(
                template === "free"
                  ? "propositions.add.template_free_hint"
                  : "propositions.add.template_hint",
                { name: subject.name },
              )
            : t("propositions.add.template_no_subject")}
        </p>
        {#if asking}
          <div class="ask" role="group" aria-labelledby={`${id}-ask`}>
            <p id={`${id}-ask`} role="status">
              {t("propositions.add.template_ask")}
            </p>
            <Button
              label={t("propositions.add.template_replace")}
              onclick={() => void answerAsk(true)}
            />
            <Button
              label={t("propositions.add.template_keep")}
              onclick={() => void answerAsk(false)}
            />
          </div>
        {/if}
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
      {#if failure}<p class="error" role="alert">{failure}</p>{/if}
    </div>
  </div>
  {#snippet footer()}
    <Button
      label={t("propositions.add.cancel")}
      disabled={saving}
      onclick={() => {
        open = false;
        ondrop(now);
      }}
    />
    <Button
      label={t("propositions.add.create")}
      variant="primary"
      disabled={!ready}
      busy={saving}
      onclick={() => void submit()}
    />
  {/snippet}
</Dialog>

<style>
  .notice {
    margin-block-end: var(--space-3);
  }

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

  .ask,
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
