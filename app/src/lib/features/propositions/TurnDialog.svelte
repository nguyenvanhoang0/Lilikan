<!-- Hộp thêm lượt và sửa lượt (phiếu P-E21, P-F34; khung thêm lượt của A8 mục 1): đủ tám loại. Trường bắt buộc theo
     `m06_prop/turn_types.rs`, chép ở `kindFields`. -->
<script lang="ts">
  import { untrack } from "svelte";
  import { t } from "../../i18n/translate";
  import Button from "../../ui/basic/Button.svelte";
  import Checkbox from "../../ui/basic/Checkbox.svelte";
  import SegmentedControl from "../../ui/basic/SegmentedControl.svelte";
  import TextField from "../../ui/basic/TextField.svelte";
  import Dialog from "../../ui/overlay/Dialog.svelte";
  import Dropdown from "../../ui/overlay/Dropdown.svelte";
  import Picker from "../../ui/overlay/Picker.svelte";
  import DraftNotice from "./DraftNotice.svelte";
  import {
    answerText,
    chapterLabel,
    peopleGroups,
    personName,
    placeLabel,
    placeOption,
    turnPlaces,
  } from "./labels";
  import SharedProfiles from "./SharedProfiles.svelte";
  import { message } from "../../workspace/idea-writes";
  import { askAboutForm } from "../../workspace/pending-form.svelte";
  import {
    COMMON_KINDS,
    heldBefore,
    isBeforeStart,
    kindFields,
    OTHER_KINDS,
    READER,
    readerReaction,
    type Board,
    type CopyProfile,
    type PropositionView,
    type Reaction,
    type SpokenAnswer,
    type Turn,
    type TurnDraft,
    type TurnEntry,
    type TurnFields,
    type TurnKind,
  } from "./propositions";

  interface Props {
    open: boolean;
    board: Board;
    proposition: PropositionView;
    byChapter: boolean;
    // Lượt đang sửa; trống là thêm lượt mới.
    turn?: Turn | null;
    // Chỗ chọn sẵn khi sửa, thay cho chỗ của lượt: gắn cảnh cho một việc đang gắn cả Chương.
    atScene?: string;
    // Cảnh có con trỏ, trống khi không mở từ bài đang viết.
    writingSceneId: string;
    // Ghi ở chỗ sớm hơn chỗ bắt đầu thì dời luôn chỗ bắt đầu; bản mẫu chưa làm được.
    canMoveStart: boolean;
    // Nháp của lần mở trước.
    kept: TurnDraft | null;
    // Đóng mà chưa lưu: Esc, × giữ nháp; «Hủy» bỏ. `null` là hộp còn như lúc mới mở.
    onkeep: (draft: TurnDraft | null) => void;
    ondrop: (draft: TurnDraft | null) => void;
    // Chờ lõi trả lời; lỗi thì hộp ở lại với đủ điều đã nhập.
    onsave: (entry: TurnEntry) => Promise<void>;
    oncopyprofile?: CopyProfile;
  }

  let {
    open = $bindable(),
    board,
    proposition,
    byChapter,
    turn = null,
    atScene,
    writingSceneId,
    canMoveStart,
    kept,
    onkeep,
    ondrop,
    onsave,
    oncopyprofile,
  }: Props = $props();

  const NEGATED = "not:";
  const REACTIONS: readonly Reaction[] = ["believe", "doubt", "disbelieve"];

  const given = untrack<TurnFields | null>(() => turn ?? proposition.draft);
  const places = untrack(() => turnPlaces(board, proposition, byChapter));

  // Hộp lúc mới mở.
  const preset: TurnDraft = {
    kind: given?.kind ?? "say",
    from: given?.from ?? [],
    // Việc gắn cảnh hay Chương thì người đọc cũng thấy, trừ khi tác giả giấu (luật R5 của A8).
    to: given?.to.map(({ subject }) => subject) ?? [READER],
    reactions: Object.fromEntries(
      given?.to.flatMap(({ subject, reaction }) =>
        reaction ? [[subject, reaction]] : [],
      ) ?? [],
    ),
    answer: given?.answer
      ? `${given.answer.negated ? NEGATED : ""}${given.answer.answer_id}`
      : "",
    implies_open: !!given?.implication,
    implied_id: given?.implication?.proposition_id ?? "",
    implied_answer: given?.implication?.answer_id ?? "",
    quote: given?.quote ?? "",
    known_at: "",
  };
  const presetScene = $derived.by(() => {
    const { start_scene_id, turns } = proposition;
    const writing =
      writingSceneId !== "" &&
      !isBeforeStart(board.scenes, writingSceneId, start_scene_id, byChapter)
        ? writingSceneId
        : undefined;
    return placeOption(
      board.scenes,
      atScene ??
        given?.scene_id ??
        writing ??
        turns.at(-1)?.scene_id ??
        start_scene_id,
      places,
    );
  });
  // Người, chỗ, đáp án không còn sau khi hộp đóng thì bỏ khỏi nháp.
  const first = untrack(() => (kept ? stillThere(kept) : preset));

  let kind = $state<TurnKind>(first.kind);
  // Chưa chọn thì theo chỗ đoán, vì cảnh có con trỏ có thể tới sau khi hộp đã mở.
  let pickedScene = $state(first.scene_id);
  const sceneId = $derived(pickedScene ?? presetScene);
  let from = $state<string[]>([...first.from]);
  let to = $state<string[]>([...first.to]);
  let reactions = $state<Record<string, Reaction>>({ ...first.reactions });
  let answer = $state(first.answer);
  let impliesOpen = $state(first.implies_open);
  let impliedId = $state(first.implied_id);
  let impliedAnswer = $state(first.implied_answer);
  let quote = $state(first.quote);
  let knownAt = $state(first.known_at);
  let saving = $state(false);
  let failure = $state("");

  const needs = $derived(kindFields(kind));
  const scene = $derived(
    board.scenes.find(({ scene_id }) => scene_id === sceneId),
  );
  const start = $derived(
    board.scenes.find(
      ({ scene_id }) => scene_id === proposition.start_scene_id,
    ),
  );

  // ---------- người đã biết từ trước (hàng 12) ----------

  const earlierPlaces = $derived(
    places.slice(
      0,
      Math.max(
        places.findIndex(({ value }) => value === sceneId),
        0,
      ),
    ),
  );
  const characters = $derived(to.filter((id) => id !== READER));
  const canKnow = $derived(
    canMoveStart &&
      turn === null &&
      characters.length > 0 &&
      to.includes(READER) &&
      earlierPlaces.length > 0,
  );
  const knownScene = $derived(
    canKnow && earlierPlaces.some(({ value }) => value === knownAt)
      ? knownAt
      : "",
  );

  const firstScene = $derived(knownScene || sceneId);
  const early = $derived(
    isBeforeStart(
      board.scenes,
      firstScene,
      proposition.start_scene_id,
      byChapter,
    ),
  );
  const blocked = $derived(
    early && (!canMoveStart || !!proposition.start_held),
  );
  const firstPlace = $derived(
    board.scenes.find(({ scene_id }) => scene_id === firstScene),
  );
  // Timeline tắt mà Chương có việc gắn cảnh: việc gắn cả Chương sẽ đứng trước cảnh đầu khi bật lại.
  const mixed = $derived(
    byChapter &&
      proposition.turns.some(
        ({ turn_id, scene_id }) =>
          turn_id !== turn?.turn_id &&
          scene_id === sceneId &&
          proposition.held_scenes?.has(turn_id),
      ),
  );
  // Dời việc đang gắn cảnh sang Chương khác lúc Timeline tắt thì lõi bỏ cảnh.
  const lostScene = $derived(
    turn && sceneId !== turn.scene_id
      ? proposition.held_scenes?.get(turn.turn_id)
      : undefined,
  );
  let form = $state<HTMLElement>();
  // Hộp vừa mở đưa focus vào nút ×, bấm Enter là đóng ngay (HD-204): chuyển sang «Loại». Mở để chọn cảnh thì sang ô cảnh.
  $effect(() => {
    if (!open) return;
    form
      ?.querySelector<HTMLElement>(
        atScene === undefined
          ? '[role="radio"][tabindex="0"], [role="radio"]'
          : '[data-turn-place] [role="combobox"]',
      )
      ?.focus();
  });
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

  const spoken = $derived.by<SpokenAnswer | null>(() => {
    if (!needs.answer || answer === "") return null;
    const negated = answer.startsWith(NEGATED);
    return {
      answer_id: negated ? answer.slice(NEGATED.length) : answer,
      negated,
    };
  });
  // Tác giả chưa chọn thì theo điều Độc giả đang giữ ngay trước chỗ này.
  const readerPreset = $derived(
    readerReaction(
      heldBefore(proposition, board.scenes, sceneId, READER, turn?.turn_id),
      spoken,
      proposition.answers,
    ),
  );
  const reactionOf = (person: string): Reaction | undefined =>
    reactions[person] ?? (person === READER ? readerPreset : undefined);

  const missing = $derived(
    [
      needs.from && from.length === 0 && "from",
      to.length === 0 && "to",
      needs.answer && answer === "" && "answer",
      needs.reaction === "required" &&
        to.some((id) => !reactionOf(id)) &&
        "reaction",
      needs.implication && impliedId && !impliedAnswer && "implied",
    ].filter((field) => typeof field === "string" && field !== ""),
  );

  function stillThere(draft: TurnDraft): TurnDraft {
    const person = (id: string) =>
      id === READER || board.people.some((item) => item.id === id);
    const at = (id: string | undefined) =>
      places.find(({ value }) => value === id)?.value;
    const has = (
      { answers: list }: Pick<PropositionView, "answers">,
      value: string,
    ) =>
      list.some(
        ({ answer_id }) => answer_id === value || NEGATED + answer_id === value,
      );
    const implied = board.propositions.find(
      ({ proposition_id }) => proposition_id === draft.implied_id,
    );
    return {
      ...draft,
      scene_id: at(draft.scene_id),
      known_at: at(draft.known_at) ?? "",
      from: draft.from.filter(person),
      to: draft.to.filter(person),
      answer: has(proposition, draft.answer) ? draft.answer : "",
      implied_id: implied ? draft.implied_id : "",
      implied_answer:
        implied && has(implied, draft.implied_answer)
          ? draft.implied_answer
          : "",
    };
  }

  const now = $derived.by<TurnDraft | null>(() => {
    const draft: TurnDraft = {
      kind,
      from: $state.snapshot(from),
      to: $state.snapshot(to),
      reactions: $state.snapshot(reactions),
      answer,
      implies_open: impliesOpen,
      implied_id: impliedId,
      implied_answer: impliedAnswer,
      quote,
      known_at: knownAt,
      scene_id: pickedScene,
    };
    return JSON.stringify(draft) === JSON.stringify(preset) ? null : draft;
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
    kind = preset.kind;
    pickedScene = undefined;
    from = [...preset.from];
    to = [...preset.to];
    reactions = { ...preset.reactions };
    answer = preset.answer;
    impliesOpen = preset.implies_open;
    impliedId = preset.implied_id;
    impliedAnswer = preset.implied_answer;
    quote = preset.quote;
    knownAt = preset.known_at;
    form?.querySelector<HTMLElement>('[role="radio"]')?.focus();
  }

  function hide(hidden: boolean): void {
    to = hidden ? to.filter((id) => id !== READER) : [...to, READER];
  }

  // Sửa một lượt mà chưa đổi gì thì không có gì để ghi; chọn cảnh cho việc gắn cả Chương thì chỗ đã khác sẵn.
  const same = $derived(
    turn !== null && now === null && sceneId === turn.scene_id,
  );

  async function submit(): Promise<void> {
    if (missing.length > 0 || blocked || saving || same) return;
    const fields: TurnFields = {
      scene_id: sceneId,
      kind,
      from: needs.from ? $state.snapshot(from) : [],
      to: to.map((subject) => ({
        subject,
        reaction: needs.reaction ? (reactionOf(subject) ?? null) : null,
      })),
      answer: spoken,
      implication:
        needs.implication && impliedId
          ? { proposition_id: impliedId, answer_id: impliedAnswer }
          : null,
      quote: quote.trim() || null,
    };
    const part = (wanted: (id: string) => boolean) =>
      fields.to.filter(({ subject }) => wanted(subject));
    saving = true;
    failure = "";
    try {
      await onsave(
        knownScene
          ? {
              fields: { ...fields, to: part((id) => id === READER) },
              known: {
                ...fields,
                scene_id: knownScene,
                to: part((id) => id !== READER),
              },
            }
          : { fields },
      );
    } catch (cause) {
      failure = message(cause);
    } finally {
      saving = false;
    }
  }
</script>

<Dialog
  bind:open
  title={t(
    turn ? "propositions.new_turn.edit_title" : "propositions.new_turn.title",
  )}
  size="preview"
  busy={saving}
  oncancel={() => onkeep(now)}
>
  <div class="form" bind:this={form}>
    {#if resumed}<DraftNotice onrestart={restart} />{/if}
    <div class="line">
      <span class="label">{t("propositions.new_turn.kind")}</span>
      <SegmentedControl
        label={t("propositions.new_turn.kind")}
        options={COMMON_KINDS.map((value) => ({
          value,
          label: t(`propositions.kind.${value}`),
        }))}
        value={kind}
        onchange={(value: TurnKind) => (kind = value)}
      />
      <Dropdown
        label={t("propositions.new_turn.other_kind")}
        options={OTHER_KINDS.map((value) => ({
          value,
          label: t(`propositions.kind.${value}`),
          description: t(`propositions.kind_hint.${value}`),
        }))}
        value={kind}
        onchange={(value: string) => (kind = value as TurnKind)}
      />
    </div>
    <p data-kind-hint>{t(`propositions.kind_hint.${kind}`)}</p>
    <div data-turn-place>
      <Dropdown
        label={t(
          byChapter
            ? "propositions.new_turn.place_chapter"
            : "propositions.new_turn.place",
        )}
        options={places}
        value={sceneId}
        onchange={(value: string) => (pickedScene = value)}
      />
    </div>
    {#if early && start}
      <p role="status" data-before-start>
        {#if proposition.start_held && canMoveStart}
          {t("propositions.new_turn.start_held")}
        {:else if canMoveStart && firstPlace}
          {t("propositions.new_turn.moves_start", {
            start: placeLabel(start, byChapter),
            place: placeLabel(firstPlace, byChapter),
          })}
        {:else}
          {t("propositions.new_turn.before_start", {
            chapter: chapterLabel(start),
          })}
        {/if}
      </p>
    {/if}
    {#if lostScene}
      <p role="status" data-loses-scene>
        {t("propositions.place.loses_scene", { scene: lostScene })}
      </p>
    {/if}
    {#if mixed}
      <p role="status" data-whole-note>
        {t("propositions.new_turn.whole_note")}
      </p>
    {/if}
    {#if needs.from}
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
    <Checkbox
      label={t("propositions.new_turn.hide_reader")}
      checked={!to.includes(READER)}
      onchange={hide}
    />
    {#if oncopyprofile}
      <SharedProfiles
        profiles={board.shared_people ?? []}
        oncopy={oncopyprofile}
        oncopied={(person: string) => (to = [...to, person])}
      />
    {/if}
    {#if canKnow}
      <div class="line" data-known>
        <Checkbox
          label={t(
            characters.length === 1
              ? "propositions.new_turn.known"
              : "propositions.new_turn.known_many",
          )}
          checked={knownScene !== ""}
          onchange={(checked: boolean) =>
            (knownAt = checked ? (earlierPlaces.at(-1)?.value ?? "") : "")}
        />
        {#if knownScene}
          <Dropdown
            label={t("propositions.new_turn.known_at")}
            options={earlierPlaces}
            value={knownScene}
            onchange={(value: string) => (knownAt = value)}
          />
          <p>
            {t("propositions.new_turn.known_hint", {
              names: characters.map((id) => personName(board, id)).join(", "),
              place: placeLabel(scene ?? null, byChapter),
            })}
          </p>
        {/if}
      </div>
    {/if}
    {#if needs.answer}
      <Dropdown
        label={t("propositions.new_turn.answer")}
        options={answers}
        bind:value={answer}
      />
    {/if}
    {#if needs.reaction && to.length > 0}
      <fieldset data-reactions>
        <legend>
          {t(
            needs.reaction === "required"
              ? "propositions.new_turn.reactions"
              : "propositions.new_turn.reactions_optional",
          )}
        </legend>
        {#each to as person (person)}
          <div class="line">
            <span class="who">{personName(board, person)}</span>
            <SegmentedControl
              label={personName(board, person)}
              options={REACTIONS.map((value) => ({
                value,
                label: t(`propositions.reaction.${value}`),
              }))}
              value={reactionOf(person) ?? ("" as Reaction)}
              onchange={(value: Reaction) => (reactions[person] = value)}
            />
          </div>
        {/each}
      </fieldset>
    {/if}
    <div class="wide">
      <TextField label={t("propositions.new_turn.quote")} bind:value={quote} />
    </div>
    {#if needs.implication}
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
      disabled={saving}
      onclick={() => {
        open = false;
        ondrop(now);
      }}
    />
    <Button
      label={t(
        turn ? "propositions.new_turn.edit_save" : "propositions.new_turn.save",
      )}
      variant="primary"
      disabled={missing.length > 0 || blocked || same}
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

  .wide {
    inline-size: 100%;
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
