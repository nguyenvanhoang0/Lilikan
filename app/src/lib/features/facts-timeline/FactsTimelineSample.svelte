<!-- Nối tab Wiki × Timeline với sổ mẫu (phiếu P-E24), xem ở `#/p/facts-timeline`. Tham số: `?profile=<id>`,
     `?chapter=<id>` mở đúng giao điểm, `?state=` chọn tình huống, `?case=facts` cùng `off` là dữ kiện theo mốc tắt. -->
<script lang="ts">
  import { t } from "../../i18n/translate";
  import type { FeatureViewProps } from "../../shell/registry";
  import { showToast } from "../../shell/toast";
  import { viewState } from "../../shell/view-state";
  import type { EditFields, FactItem, RecordFields } from "./facts";
  import FactsTimeline from "./FactsTimeline.svelte";
  import {
    attributeName,
    chapterName,
    factValue,
    rangeText,
    spanAt,
    spanText,
  } from "./labels";
  import { sampleStore } from "./sample";

  let { params }: FeatureViewProps = $props();

  const situation = $derived(viewState(params));
  const store = $derived(sampleStore(situation));
  const board = $derived(store.board());
  const offCause = $derived(
    params.get("case") === "facts" ? "facts" : "timeline",
  );

  let view = $state<{ keepFocus: () => Promise<void> }>();

  function undoable(message: string, undo: () => void): void {
    showToast({
      message,
      onundo: () => {
        undo();
        showToast({ message: t("facts_timeline.toast.undone") });
        // Nút đã gọi lệnh có thể không còn, khi đó khung nhận lại focus.
        void view?.keepFocus();
      },
    });
  }

  function names(profileId: string, code: string) {
    return {
      attribute: attributeName(board, code),
      profile:
        board.profiles.find(({ profile_id }) => profile_id === profileId)
          ?.title ?? "",
    };
  }

  function record(fields: RecordFields): boolean {
    const undo = store.record(fields);
    if (!undo) return false;
    const chapter = board.chapters.find(
      ({ chapter_id }) => chapter_id === fields.chapter_id,
    );
    undoable(
      t("facts_timeline.toast.recorded", {
        ...names(fields.profile_id, fields.attribute_code),
        chapter: chapterName(chapter),
      }),
      undo,
    );
    return true;
  }

  function edit(fact: FactItem, fields: EditFields): void {
    const undo = store.edit(fact.fact_id, fields);
    undoable(
      t(
        "facts_timeline.toast.edited",
        names(fact.profile_id, fact.attribute_code),
      ),
      undo,
    );
  }

  // Bản ghi trước không kéo dài thay (P-M63 Bất biến 3), nên nói rõ Chương đang xem còn gì.
  function remove(fact: FactItem, chapter: number): void {
    const removed = t("facts_timeline.toast.removed", {
      ...names(fact.profile_id, fact.attribute_code),
      value: factValue(fact),
      range: rangeText(board, fact),
    });
    const undo = store.remove(fact.fact_id);
    const row = store
      .board()
      .rows.find(
        ({ profile_id, attribute_code }) =>
          profile_id === fact.profile_id &&
          attribute_code === fact.attribute_code,
      );
    const left = row && spanAt(row, chapter);
    undoable(
      left && left.status !== "empty"
        ? t("facts_timeline.toast.removed_left", {
            removed,
            left: spanText(left),
          })
        : t("facts_timeline.toast.removed_empty", { removed }),
      undo,
    );
  }
</script>

{#key params.toString()}
  <FactsTimeline
    bind:this={view}
    {board}
    {situation}
    {offCause}
    initialProfileId={params.get("profile")}
    initialChapterId={params.get("chapter")}
    onrecord={record}
    onedit={edit}
    onremove={remove}
    onopentools={() =>
      showToast({ message: t(`facts_timeline.toast.tools_${offCause}`) })}
  />
{/key}
