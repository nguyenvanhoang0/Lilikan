<!-- Nối bảng Ý tưởng với kho mẫu (phiếu P-B69), xem ở `#/p/idea-panel-sample` và ở cột công cụ của `#/p/tool-rail`. -->
<script lang="ts">
  import type { FeatureViewProps } from "../../shell/registry";
  import { viewState } from "../../shell/view-state";
  import type { AttachTarget } from "./ideas";
  import IdeaPanel from "./IdeaPanel.svelte";
  import { CHAPTER_ID, SAMPLE_TARGETS, sampleStore, STORY_ID } from "./sample";

  let { params }: FeatureViewProps = $props();

  const store = $derived(sampleStore(viewState(params), params.get("case")));

  function attach(ideaId: string, target: AttachTarget) {
    const outcome = store.attach(ideaId, target);
    return outcome.kind === "done" ? outcome.undo : undefined;
  }

  // Nhóm Ý tưởng của Thư viện thuộc P-B68; bản mẫu mở Thư viện. `onback` của cột công cụ chỉ đóng bảng.
  function openLibrary(): void {
    globalThis.location.hash = "#/";
  }
</script>

<IdeaPanel
  ideas={store.ideas}
  place={{ story_id: STORY_ID, target_id: CHAPTER_ID }}
  targets={SAMPLE_TARGETS}
  situation={store.situation}
  bind:draft={store.draft}
  bind:filter={store.filter}
  onsave={(text: string) => store.capture(text, STORY_ID)}
  onattach={attach}
  onretry={() => store.retry()}
  onlibrary={openLibrary}
/>
