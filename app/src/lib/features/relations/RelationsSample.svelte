<!-- Nối tab Quan hệ với sổ mẫu (phiếu P-E37), xem ở `#/p/relations?id=<id hồ sơ>`; `&state=` chọn tình huống. -->
<script lang="ts">
  import { t } from "../../i18n/translate";
  import type { FeatureViewProps } from "../../shell/registry";
  import { showToast } from "../../shell/toast";
  import { viewState, withViewState } from "../../shell/view-state";
  import { sentence } from "./labels";
  import type { Gender } from "./family";
  import type { RelationDraft, Span } from "./relations";
  import RelationsTab from "./RelationsTab.svelte";
  import { resolveProfile, sampleStore } from "./sample";

  let { params }: FeatureViewProps = $props();

  const situation = $derived(viewState(params));
  const store = $derived(sampleStore(situation));
  const board = $derived(store.board());
  const profileId = $derived(resolveProfile(params.get("id")));

  const profileHref = (id: string) =>
    `#/p/relations?${withViewState(new URLSearchParams({ id }), situation)}`;

  function undoable(message: string, undo: () => void): void {
    showToast({
      message,
      onundo: () => {
        undo();
        showToast({ message: t("relations.toast.undone") });
      },
    });
  }

  function nameOf(relationId: string): string {
    const relation = [
      ...board.relations,
      ...board.removed.map((entry) => entry.relation),
    ].find(({ relation_id }) => relation_id === relationId);
    return relation ? sentence(board, relation) : "";
  }

  function add(draft: RelationDraft): void {
    const relation = sentence(board, draft);
    const married = store.marriedAlready(draft);
    undoable(
      married
        ? t("relations.toast.added_spouse", {
            relation,
            profile: board.profiles.get(married)?.title ?? "",
          })
        : t("relations.toast.added", { relation }),
      store.add(draft),
    );
  }

  function setGender(id: string, gender: Gender): void {
    undoable(
      t("relations.toast.gender", {
        profile: board.profiles.get(id)?.title ?? "",
        gender: t(`relations.gender.${gender}`),
      }),
      store.setGender(id, gender),
    );
  }

  function setSpans(relationId: string, spans: readonly Span[]): void {
    const relation = nameOf(relationId);
    undoable(
      t("relations.toast.edited", { relation }),
      store.setSpans(relationId, spans),
    );
  }

  function remove(relationId: string, attitudeIds: readonly string[]): void {
    const relation = nameOf(relationId);
    undoable(
      attitudeIds.length > 0
        ? t("relations.toast.removed_with", {
            relation,
            count: attitudeIds.length,
          })
        : t("relations.toast.removed", { relation }),
      store.remove(relationId, attitudeIds),
    );
  }

  function restore(relationId: string): void {
    const relation = nameOf(relationId);
    undoable(
      t("relations.toast.restored", { relation }),
      store.restore(relationId),
    );
  }
</script>

<!-- Sang hồ sơ hay tình huống khác thì về cách xem đầu và đóng mọi hộp. -->
{#key params.toString()}
  <RelationsTab
    {board}
    {situation}
    {profileId}
    {profileHref}
    oncheck={(draft: RelationDraft) => store.check(draft)}
    onadd={add}
    onspans={setSpans}
    onremove={remove}
    onrestore={restore}
    ongender={setGender}
    onrestoretype={(typeId: string) => store.restoreType(typeId)}
  />
{/key}
