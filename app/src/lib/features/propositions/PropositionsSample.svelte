<!-- Nối tab Mệnh đề với sổ mẫu (phiếu P-E21), xem ở `#/p/propositions`. Tham số: `?proposition=<id>` mở thẳng một mệnh
     đề, `?case=no_timeline` ghi cột theo Chương, `?state=` chọn tình huống. -->
<script lang="ts">
  import { t } from "../../i18n/translate";
  import type { FeatureViewProps } from "../../shell/registry";
  import { showToast } from "../../shell/toast";
  import { viewState } from "../../shell/view-state";
  import { placeLabel } from "./labels";
  import type { PropositionFields, TurnFields } from "./propositions";
  import PropositionsTab from "./PropositionsTab.svelte";
  import { OPEN_SCENE, sampleStore } from "./sample";

  let { params }: FeatureViewProps = $props();

  const situation = $derived(viewState(params));
  const byChapter = $derived(params.get("case") === "no_timeline");
  const store = $derived(sampleStore(situation));
  const board = $derived(store.board());

  function undoable(message: string, undo: () => void): void {
    showToast({
      message,
      onundo: () => {
        undo();
        showToast({ message: t("propositions.toast.undone") });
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

  function create(fields: PropositionFields): string {
    const { id, undo } = store.create(fields);
    undoable(
      t("propositions.toast.created", { question: fields.question }),
      undo,
    );
    return id;
  }

  function addTurn(id: string, fields: TurnFields): string {
    const { id: turnId, undo } = store.addTurn(id, fields);
    undoable(
      t("propositions.toast.turn_added", { place: place(fields.scene_id) }),
      undo,
    );
    return turnId;
  }

  function removeTurn(id: string, turnId: string): void {
    const label = turnPlace(id, turnId);
    undoable(
      t("propositions.toast.turn_removed", { place: label }),
      store.removeTurn(id, turnId),
    );
  }

  function setFinal(id: string, answerId: string, answer: string): void {
    undoable(
      t("propositions.toast.final", { answer }),
      store.setFinal(id, answerId),
    );
  }
</script>

{#key params.toString()}
  <PropositionsTab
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
  />
{/key}
