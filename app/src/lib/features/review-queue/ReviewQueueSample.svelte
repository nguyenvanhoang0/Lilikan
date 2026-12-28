<!-- Nối Cần xử lý với kho mẫu (phiếu P-B81). Các màn đích thuộc phiếu khác nên nút làm tiếp chưa mở màn nào. -->
<script lang="ts">
  import type { FeatureViewProps } from "../../shell/registry";
  import { viewState, withViewState } from "../../shell/view-state";
  import type { ReviewState } from "./queue";
  import ReviewQueue from "./ReviewQueue.svelte";
  import { SAMPLE_STORY, sampleHiddenSources, sampleStore } from "./sample";

  let { params, onback }: FeatureViewProps = $props();

  const store = $derived(sampleStore(viewState(params), params.get("case")));

  // Bỏ `item` khỏi địa chỉ, thay chính mục lịch sử này: Lùi về màn thì bộ lọc đang giữ còn nguyên.
  function dropItem() {
    const next = withViewState(params, viewState(params));
    next.delete("item");
    const query = next.toString();
    globalThis.location.replace(
      `#/p/review-queue-sample${query === "" ? "" : `?${query}`}`,
    );
  }
</script>

{#key store}
  <ReviewQueue
    story={SAMPLE_STORY}
    items={store.items}
    hiddenSources={sampleHiddenSources(store.situation)}
    situation={store.situation}
    focusId={params.get("item")}
    onfocused={dropItem}
    onstate={(id: string, state: ReviewState) => store.setState(id, state)}
    onrelink={(id: string, paragraphId: string) =>
      store.relink(id, paragraphId)}
    onfollow={() => {}}
    onretry={() => store.retry()}
    {onback}
    onlibrary={() => (globalThis.location.hash = "#/library")}
  />
{/key}
