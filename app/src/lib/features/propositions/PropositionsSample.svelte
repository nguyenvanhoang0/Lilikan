<!-- Nối tab Mệnh đề với sổ mẫu (phiếu P-E21), xem ở `#/p/propositions-sample`. Tham số: `?proposition=<id>` mở thẳng một mệnh
     đề, `?case=no_timeline` ghi cột theo Chương, `?case=closing` thêm các mệnh đề mẫu của điểm kết thúc (P-E50),
     `?state=` chọn tình huống. -->
<script lang="ts">
  import { t } from "../../i18n/translate";
  import type { FeatureViewProps } from "../../shell/registry";
  import { showToast } from "../../shell/toast";
  import { viewState } from "../../shell/view-state";
  import { finalText, closingPlaceLabel, placeLabel } from "./labels";
  import {
    finalsWith,
    type ClosingKind,
    type ClosingOptions,
    type ClosingPlace,
    type FocusReturn,
    type PropositionFields,
    type TurnEntry,
  } from "./propositions";
  import PropositionsTab from "./PropositionsTab.svelte";
  import { OPEN_SCENE, sampleStore } from "./sample";

  let { params }: FeatureViewProps = $props();

  const situation = $derived(viewState(params));
  const byChapter = $derived(params.get("case") === "no_timeline");
  const store = $derived(
    sampleStore(situation, params.get("case") === "closing"),
  );
  const board = $derived(store.board(byChapter));

  let tab = $state<FocusReturn>();

  function undoable(
    message: string,
    undo: () => void,
    focus: "closing" | "heading" = "heading",
  ): void {
    showToast({
      message,
      onundo: () => {
        undo();
        showToast({ message: t("propositions.toast.undone") });
        void tab?.returnFocus(focus);
      },
    });
  }

  function place(sceneId: string | undefined): string {
    const scene = board.scenes.find(({ scene_id }) => scene_id === sceneId);
    return placeLabel(scene ?? null, byChapter);
  }

  function turnPlace(id: string, turnId: string): string {
    const turn = board.propositions
      .find(({ proposition_id }) => proposition_id === id)
      ?.turns.find(({ turn_id }) => turn_id === turnId);
    return place(turn?.scene_id);
  }

  function create(fields: PropositionFields): Promise<string> {
    const { id, undo } = store.create(fields);
    undoable(
      t("propositions.toast.created", { question: fields.question }),
      undo,
    );
    return Promise.resolve(id);
  }

  function addTurn(id: string, { fields }: TurnEntry): Promise<string> {
    const { id: turnId, undo } = store.addTurn(id, fields);
    undoable(
      t("propositions.toast.turn_added", { place: place(fields.scene_id) }),
      undo,
    );
    return Promise.resolve(turnId);
  }

  function removeTurn(id: string, turnId: string): void {
    const label = turnPlace(id, turnId);
    undoable(
      t("propositions.toast.turn_removed", { place: label }),
      store.removeTurn(id, turnId),
    );
  }

  function setFinal(id: string, answerId: string, final: boolean): void {
    const answers =
      board.propositions.find(({ proposition_id }) => proposition_id === id)
        ?.answers ?? [];
    const finals = finalsWith(answers, answerId, final);
    undoable(finalText(answers, finals), store.setFinal(id, finals));
  }

  function close(id: string, closingAt: ClosingPlace, kind: ClosingKind): void {
    undoable(
      t("propositions.toast.closed", {
        place: closingPlaceLabel(board, closingAt, byChapter),
        kind: t(`propositions.closing.kind.${kind}`),
      }),
      store.close(id, closingAt, kind),
      "closing",
    );
  }
</script>

{#key params.toString()}
  <PropositionsTab
    bind:this={tab}
    {board}
    {situation}
    {byChapter}
    currentSceneId={OPEN_SCENE}
    initialId={params.get("proposition")}
    oncreate={create}
    onaddturn={addTurn}
    onremoveturn={removeTurn}
    onswitchturn={(id: string, turnId: string, on: boolean) =>
      store.setTurnHidden(id, turnId, !on)}
    onsetfinal={setFinal}
    suggestClosing={(
      id: string,
      closingAt: ClosingPlace,
      options: ClosingOptions,
    ) => store.suggestClosing(id, closingAt, options)}
    onclose={close}
    onreopen={(id: string) =>
      undoable(t("propositions.toast.reopened"), store.reopen(id), "closing")}
    onkeepclosed={(id: string) =>
      undoable(t("propositions.toast.kept"), store.keepClosed(id), "closing")}
  />
{/key}
