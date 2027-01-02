<!-- Hộp chọn lại chỗ của một lượt (phiếu P-E42): lượt gắn cả Chương mà Chương đã chia cảnh, lượt mất cảnh, hay dời sang
     chỗ khác. Nội dung lượt giữ nguyên. -->
<script lang="ts">
  import { untrack } from "svelte";
  import { t } from "../../i18n/translate";
  import Button from "../../ui/basic/Button.svelte";
  import Dialog from "../../ui/overlay/Dialog.svelte";
  import Dropdown from "../../ui/overlay/Dropdown.svelte";
  import { message } from "../../workspace/idea-writes";
  import { askAboutForm } from "../../workspace/pending-form.svelte";
  import DraftNotice from "./DraftNotice.svelte";
  import { chapterLabel, placeOption, turnPlaces, turnText } from "./labels";
  import {
    isBeforeStart,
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
    // Nháp của lần mở trước: chỗ đã chọn.
    kept: string | null;
    // Đóng mà chưa lưu: Esc, × giữ nháp; «Hủy» bỏ. `null` là hộp còn như lúc mới mở.
    onkeep: (sceneId: string | null) => void;
    ondrop: (sceneId: string | null) => void;
    onsave: (sceneId: string) => Promise<void>;
  }

  let {
    open = $bindable(),
    board,
    proposition,
    turn,
    byChapter,
    kept,
    onkeep,
    ondrop,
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
  const preset = untrack(() =>
    placeOption(board.scenes, first?.scene_id ?? "", places),
  );
  let sceneId = $state(
    untrack(() => places.find(({ value }) => value === kept)?.value ?? preset),
  );
  let saving = $state(false);
  let failure = $state("");

  const start = $derived(
    board.scenes.find(
      ({ scene_id }) => scene_id === proposition.start_scene_id,
    ),
  );
  const early = $derived(
    isBeforeStart(board.scenes, sceneId, proposition.start_scene_id, byChapter),
  );
  const chapterOf = (id: string) =>
    board.scenes.find(({ scene_id }) => scene_id === id)?.chapter_no;
  // Timeline tắt thì lõi không gắn lại được cảnh cũ sau khi dời.
  const heldScene = $derived(proposition.held_scenes?.get(turn.turn_id));
  const losesScene = $derived(
    heldScene !== undefined && chapterOf(sceneId) !== chapterOf(turn.scene_id),
  );
  const ready = $derived(sceneId !== "" && !early && sceneId !== turn.scene_id);

  const now = $derived(sceneId === preset ? null : sceneId);
  // Mở lại với nháp cũ thì báo, tới khi tác giả bắt đầu lại.
  let resumed = $state(untrack(() => now !== null));
  let form = $state<HTMLElement>();

  // Còn điều chưa lưu thì đổi màn hay đóng app phải hỏi.
  askAboutForm({
    open: () => open,
    dirty: () => now !== null,
    sending: () => saving,
    discard: () => (open = false),
  });

  function restart(): void {
    resumed = false;
    sceneId = preset;
    form?.querySelector<HTMLElement>('[role="combobox"]')?.focus();
  }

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

<Dialog
  bind:open
  title={t("propositions.place.title")}
  busy={saving}
  oncancel={() => onkeep(now)}
>
  <div class="form" data-place-dialog bind:this={form}>
    {#if resumed}<DraftNotice onrestart={restart} />{/if}
    <p>{turnText(board, proposition, turn)}</p>
    <Dropdown
      label={t(
        byChapter
          ? "propositions.new_turn.place_chapter"
          : "propositions.new_turn.place",
      )}
      options={places}
      bind:value={sceneId}
    />
    {#if early && start}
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
      disabled={saving}
      onclick={() => {
        open = false;
        ondrop(now);
      }}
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
