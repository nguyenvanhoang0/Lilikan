<!-- Nối màn đưa việc về với kho mẫu dùng chung cùng danh sách (phiếu P-B81). -->
<script lang="ts">
  import type { FeatureViewProps } from "../../shell/registry";
  import { viewState, withViewState } from "../../shell/view-state";
  import type { ReviewFinding, ReviewItem } from "./queue";
  import ReviewSource from "./ReviewSource.svelte";
  import {
    SAMPLE_FINDINGS,
    SAMPLE_STORY,
    sampleHiddenSources,
    sampleStore,
  } from "./sample";

  let { params }: FeatureViewProps = $props();

  const store = $derived(sampleStore(viewState(params), params.get("case")));
  const findings = $derived(
    SAMPLE_FINDINGS.filter(
      ({ source_part }) =>
        !sampleHiddenSources(store.situation).includes(source_part),
    ),
  );

  // Giữ tình huống để danh sách đọc đúng kho này.
  function open(item: ReviewItem) {
    const next = withViewState(params, viewState(params));
    next.set("item", item.item_id);
    globalThis.location.hash = `#/p/review-queue-sample?${next}`;
  }
</script>

<ReviewSource
  story={SAMPLE_STORY}
  {findings}
  items={store.items}
  hiddenCount={SAMPLE_FINDINGS.length - findings.length}
  situation={store.situation}
  onadd={(finding: ReviewFinding) => store.add(finding)}
  onremove={(finding: ReviewFinding) => store.remove(finding)}
  onopen={open}
  onretry={() => store.retry()}
/>
