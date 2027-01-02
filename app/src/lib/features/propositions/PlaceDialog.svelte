<!-- Hộp chọn lại chỗ của một lượt (phiếu P-E42): lượt gắn cả Chương mà Chương đã chia cảnh, lượt mất cảnh, hay dời sang
     chỗ khác. Nội dung lượt giữ nguyên. -->
<script lang="ts">
  import { tick, untrack } from "svelte";
  import { t } from "../../i18n/translate";
  import Button from "../../ui/basic/Button.svelte";
  import Dialog from "../../ui/overlay/Dialog.svelte";
  import Dropdown from "../../ui/overlay/Dropdown.svelte";
  import StartShift from "./StartShift.svelte";
  import { message } from "../../workspace/idea-writes";
  import { chapterLabel, placeOption, turnPlaces, turnText } from "./labels";
  import {
    isBeforeStart,
    needsEarlierStart,
    type Board,
    type PropositionView,
    type Turn,
  } from "./propositions";

  interface Props {
    open: boolean;
    board: Board;
    proposition: PropositionView;
    turn: Turn;
    byChapter: boolean;
    onsave: (sceneId: string) => Promise<void>;
  }

  let {
    open = $bindable(),
    board,
    proposition,
    turn,
    byChapter,
    onsave,
  }: Props = $props();

  const places = untrack(() => turnPlaces(board, proposition, byChapter));
  const at = untrack(() =>
    board.scenes.find(({ scene_id }) => scene_id === turn.scene_id),
  );
  // Việc gắn cả Chương: đề nghị cảnh đầu của chính Chương đó.
  const first = untrack(() =>
    at?.whole
      ? board.scenes.find(
          ({ chapter_no, whole }) => chapter_no === at.chapter_no && !whole,
        )
      : at,
  );
  let sceneId = $state(
    untrack(() => placeOption(board.scenes, first?.scene_id ?? "", places)),
  );
  let saving = $state(false);
  let failure = $state("");
  let form = $state<HTMLElement>();

  const start = $derived(
    board.scenes.find(
      ({ scene_id }) => scene_id === proposition.start_scene_id,
    ),
  );
  const shifts = $derived(
    needsEarlierStart(board.scenes, sceneId, proposition.start_scene_id),
  );
  let agreed = $state(false);
  // Chỗ đã chọn trước khi bấm «Trước truyện», để «Không» trả về đó.
  let kept = untrack(() => sceneId);
  const early = $derived(
    shifts
      ? proposition.start_held === true || !agreed
      : isBeforeStart(
          board.scenes,
          sceneId,
          proposition.start_scene_id,
          byChapter,
        ),
  );

  function pickPlace(value: string): void {
    if (!shifts) kept = sceneId;
    sceneId = value;
  }

  // Nút vừa bấm biến mất cùng câu hỏi, nên đưa focus về ô chỗ.
  async function answerShift(yes: boolean): Promise<void> {
    agreed = yes;
    if (!yes) sceneId = kept;
    await tick();
    form?.querySelector<HTMLElement>('[role="combobox"]')?.focus();
  }
  const chapterOf = (id: string) =>
    board.scenes.find(({ scene_id }) => scene_id === id)?.chapter_no;
  // Timeline tắt thì lõi không gắn lại được cảnh cũ sau khi dời.
  const heldScene = $derived(proposition.held_scenes?.get(turn.turn_id));
  const losesScene = $derived(
    heldScene !== undefined && chapterOf(sceneId) !== chapterOf(turn.scene_id),
  );
  const ready = $derived(sceneId !== "" && !early && sceneId !== turn.scene_id);

  async function submit(): Promise<void> {
    if (!ready || saving) return;
    saving = true;
    failure = "";
    try {
      await onsave(sceneId);
    } catch (cause) {
      failure = message(cause);
    } finally {
      saving = false;
    }
  }
</script>

<Dialog bind:open title={t("propositions.place.title")} busy={saving}>
  <div class="form" data-place-dialog bind:this={form}>
    <p>{turnText(board, proposition, turn)}</p>
    <Dropdown
      label={t(
        byChapter
          ? "propositions.new_turn.place_chapter"
          : "propositions.new_turn.place",
      )}
      options={places}
      value={sceneId}
      onchange={pickPlace}
    />
    {#if shifts}
      <StartShift
        held={proposition.start_held ?? false}
        {agreed}
        onagree={() => void answerShift(true)}
        onkeep={() => void answerShift(false)}
      />
    {:else if early && start}
      <p role="status" data-before-start>
        {t("propositions.new_turn.before_start", {
          chapter: chapterLabel(start),
        })}
      </p>
    {/if}
    {#if losesScene}
      <p role="status" data-loses-scene>
        {t("propositions.place.loses_scene", { scene: heldScene ?? "" })}
      </p>
    {/if}
    {#if failure}<p class="failure" role="alert">{failure}</p>{/if}
  </div>
  {#snippet footer()}
    <Button
      label={t("propositions.new_turn.cancel")}
      onclick={() => (open = false)}
    />
    <Button
      label={t("propositions.place.save")}
      variant="primary"
      disabled={!ready}
      busy={saving}
      onclick={() => void submit()}
    />
  {/snippet}
</Dialog>

<style>
  .form {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: var(--space-3);
  }

  p {
    margin: 0;
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
    overflow-wrap: anywhere;
  }

  .failure {
    color: var(--color-error-text);
  }
</style>
