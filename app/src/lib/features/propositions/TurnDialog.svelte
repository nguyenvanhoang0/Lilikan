<!-- Hộp thêm lượt (phiếu P-E21; khung thêm lượt của A8 mục 1): ba loại chứng kiến, nói, giả vờ. Trường bắt buộc theo
     `m06_prop/turn_types.rs`: loại nào cũng có người nhận; nói thì ghi phản ứng từng người. -->
<script lang="ts">
  import { untrack } from "svelte";
  import { t } from "../../i18n/translate";
  import Button from "../../ui/basic/Button.svelte";
  import SegmentedControl from "../../ui/basic/SegmentedControl.svelte";
  import Dialog from "../../ui/overlay/Dialog.svelte";
  import Dropdown from "../../ui/overlay/Dropdown.svelte";
  import Picker from "../../ui/overlay/Picker.svelte";
  import {
    answerText,
    peopleGroups,
    personName,
    placeOption,
    placeOptions,
  } from "./labels";
  import { message } from "../../workspace/idea-writes";
  import type {
    Board,
    PropositionView,
    Reaction,
    TurnFields,
  } from "./propositions";

  interface Props {
    open: boolean;
    board: Board;
    proposition: PropositionView;
    byChapter: boolean;
    // Chờ lõi trả lời; lỗi thì hộp ở lại với đủ điều đã nhập.
    onsave: (fields: TurnFields) => Promise<void>;
  }

  let {
    open = $bindable(),
    board,
    proposition,
    byChapter,
    onsave,
  }: Props = $props();

  type Kind = "witness" | "say" | "pretend";

  const NEGATED = "not:";
  const REACTIONS: readonly Reaction[] = ["believe", "doubt", "disbelieve"];

  const draft = untrack(() => proposition.draft);
  const places = untrack(() => placeOptions(board.scenes, byChapter, "last"));

  let kind = $state<Kind>(
    draft?.kind === "witness" || draft?.kind === "pretend" ? draft.kind : "say",
  );
  let sceneId = $state(
    untrack(() =>
      placeOption(
        board.scenes,
        draft?.scene_id ??
          proposition.turns.at(-1)?.scene_id ??
          proposition.start_scene_id,
        places,
      ),
    ),
  );
  let from = $state<string[]>([...(draft?.from ?? [])]);
  let to = $state<string[]>(draft?.to.map(({ subject }) => subject) ?? []);
  let reactions = $state<Record<string, Reaction>>(
    Object.fromEntries(
      draft?.to.flatMap(({ subject, reaction }) =>
        reaction ? [[subject, reaction]] : [],
      ) ?? [],
    ),
  );
  let answer = $state(
    draft?.answer
      ? `${draft.answer.negated ? NEGATED : ""}${draft.answer.answer_id}`
      : "",
  );
  let impliesOpen = $state(false);
  let saving = $state(false);
  let failure = $state("");
  let impliedId = $state("");
  let impliedAnswer = $state("");

  const scene = $derived(
    board.scenes.find(({ scene_id }) => scene_id === sceneId),
  );
  const answers = $derived(
    [false, true].flatMap((negated) =>
      proposition.answers.map(({ answer_id }) => ({
        value: `${negated ? NEGATED : ""}${answer_id}`,
        label: answerText(proposition, { answer_id, negated }),
      })),
    ),
  );
  const others = $derived([
    { value: "", label: t("propositions.new_turn.implies_none") },
    ...board.propositions
      .filter(
        ({ proposition_id }) => proposition_id !== proposition.proposition_id,
      )
      .map(({ proposition_id, question }) => ({
        value: proposition_id,
        label: question,
      })),
  ]);
  const impliedAnswers = $derived(
    board.propositions
      .find(({ proposition_id }) => proposition_id === impliedId)
      ?.answers.map(({ answer_id, text }) => ({
        value: answer_id,
        label: text,
      })) ?? [],
  );
  const missing = $derived(
    [
      kind !== "witness" && from.length === 0 && "from",
      to.length === 0 && "to",
      kind !== "witness" && answer === "" && "answer",
      kind === "say" && to.some((id) => !reactions[id]) && "reaction",
      kind === "say" && impliedId && !impliedAnswer && "implied",
    ].filter((field) => typeof field === "string" && field !== ""),
  );

  async function submit(): Promise<void> {
    if (missing.length > 0 || saving) return;
    const negated = answer.startsWith(NEGATED);
    const fields: TurnFields = {
      scene_id: sceneId,
      kind,
      from: kind === "witness" ? [] : [...from],
      to: to.map((subject) => ({
        subject,
        reaction: kind === "say" ? reactions[subject] : null,
      })),
      answer:
        kind === "witness"
          ? null
          : {
              answer_id: negated ? answer.slice(NEGATED.length) : answer,
              negated,
            },
      implication:
        kind === "say" && impliedId
          ? { proposition_id: impliedId, answer_id: impliedAnswer }
          : null,
    };
    saving = true;
    failure = "";
    try {
      await onsave(fields);
    } catch (cause) {
      failure = message(cause);
    } finally {
      saving = false;
    }
  }
</script>

<Dialog
  bind:open
  title={t("propositions.new_turn.title")}
  size="preview"
  busy={saving}
>
  <div class="form">
    <div class="line">
      <span class="label">{t("propositions.new_turn.kind")}</span>
      <SegmentedControl
        label={t("propositions.new_turn.kind")}
        options={(["witness", "say", "pretend"] as const).map((value) => ({
          value,
          label: t(`propositions.kind.${value}`),
        }))}
        value={kind}
        onchange={(value: Kind) => (kind = value)}
      />
    </div>
    <Dropdown
      label={t(
        byChapter
          ? "propositions.new_turn.place_chapter"
          : "propositions.new_turn.place",
      )}
      options={places}
      bind:value={sceneId}
    />
    {#if kind !== "witness"}
      <Picker
        label={t(
          kind === "pretend"
            ? "propositions.new_turn.from_pretend"
            : "propositions.new_turn.from",
        )}
        unit={t("propositions.add.unit_people")}
        groups={peopleGroups(board, scene, false)}
        multiple
        bind:value={from}
      />
    {/if}
    <Picker
      label={t(
        kind === "witness"
          ? "propositions.new_turn.to_witness"
          : "propositions.new_turn.to",
      )}
      unit={t("propositions.add.unit_people")}
      groups={peopleGroups(board, scene, true)}
      multiple
      bind:value={to}
    />
    {#if kind !== "witness"}
      <Dropdown
        label={t("propositions.new_turn.answer")}
        options={answers}
        bind:value={answer}
      />
    {/if}
    {#if kind === "say"}
      {#if to.length > 0}
        <fieldset data-reactions>
          <legend>{t("propositions.new_turn.reactions")}</legend>
          {#each to as person (person)}
            <div class="line">
              <span class="who">{personName(board, person)}</span>
              <SegmentedControl
                label={personName(board, person)}
                options={REACTIONS.map((value) => ({
                  value,
                  label: t(`propositions.reaction.${value}`),
                }))}
                value={reactions[person]}
                onchange={(value: Reaction) => (reactions[person] = value)}
              />
            </div>
          {/each}
        </fieldset>
      {/if}
      <div>
        <button
          type="button"
          class="toggle"
          aria-expanded={impliesOpen}
          onclick={() => (impliesOpen = !impliesOpen)}
        >
          {t("propositions.new_turn.implies")}
        </button>
        {#if impliesOpen}
          <div class="implies">
            <p>{t("propositions.new_turn.implies_hint")}</p>
            <Dropdown
              label={t("propositions.new_turn.implied_question")}
              options={others}
              value={impliedId}
              onchange={(value: string) => {
                impliedId = value;
                impliedAnswer = "";
              }}
            />
            {#if impliedId}
              <Dropdown
                label={t("propositions.new_turn.implied_answer")}
                options={impliedAnswers}
                bind:value={impliedAnswer}
              />
            {/if}
          </div>
        {/if}
      </div>
    {/if}
    <p role="status" data-missing>
      {#if missing.length > 0}
        {t("propositions.new_turn.missing", {
          fields: missing
            .map((field) => t(`propositions.new_turn.missing_${field}`))
            .join(", "),
        })}
      {/if}
    </p>
  </div>
  {#if failure}<p class="failure" role="alert">{failure}</p>{/if}
  {#snippet footer()}
    <Button
      label={t("propositions.new_turn.cancel")}
      onclick={() => (open = false)}
    />
    <Button
      label={t("propositions.new_turn.save")}
      variant="primary"
      disabled={missing.length > 0}
      busy={saving}
      onclick={() => void submit()}
    />
  {/snippet}
</Dialog>

<style>
  .failure {
    margin: var(--space-3) 0 0;
    color: var(--color-error-text);
  }

  .form {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: var(--space-3);
  }

  fieldset,
  .implies {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: var(--space-2);
    margin: 0;
    padding: 0;
    border: 0;
  }

  .implies {
    padding-block-start: var(--space-2);
  }

  legend,
  .label {
    padding: 0;
    font-size: var(--font-size-secondary);
    font-weight: var(--font-weight-medium);
    line-height: var(--line-height-secondary);
  }

  legend {
    margin-block-end: var(--space-2);
  }

  .line {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-2);
  }

  .who {
    min-inline-size: calc(var(--space-7) * 2);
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

  .toggle {
    min-block-size: var(--space-5);
    padding: 0;
    border: 0;
    background: transparent;
    color: var(--color-accent);
    font: inherit;
    cursor: pointer;
  }

  .toggle:focus-visible {
    outline: var(--focus-ring-width) solid var(--color-focus);
    border-radius: var(--radius-control);
  }
</style>
