<!-- Nối trang Lưu trữ với kho mẫu (phiếu P-B80). `?focus=` là mục vừa lưu trữ, `?case=stale` làm tác động đổi ngay sau
     khi hộp đầu tiên mở. Cần xử lý thuộc màn khác nên chỉ mở màn đó. -->
<script lang="ts">
  import type { FeatureViewProps } from "../../shell/registry";
  import { viewState, withViewState } from "../../shell/view-state";
  import { archiveRows, NO_FILTER, type ArchiveCommand } from "./archive";
  import ArchivePage from "./ArchivePage.svelte";
  import { SAMPLE_TODAY, sampleArchive } from "./sample";

  let { params }: FeatureViewProps = $props();

  const situation = $derived(viewState(params));
  const store = $derived(sampleArchive(situation, params.get("case")));
  const rows = $derived(archiveRows(store.state));

  function failedBefore(): ArchiveCommand | null {
    const row = rows.find((item) => item.name === "Sáng chợ · 3");
    return store.failed(
      row ? { kind: "restore", id: row.id, outside_volume: false } : null,
    );
  }
</script>

{#key params.toString()}
  <ArchivePage
    {rows}
    stories={store.state.stories}
    {situation}
    today={SAMPLE_TODAY}
    initialFilter={situation === "no_match"
      ? { ...NO_FILTER, query: "tuyết rơi" }
      : NO_FILTER}
    focusId={params.get("focus")}
    failed={failedBefore()}
    onrun={(command: ArchiveCommand) => store.run(command)}
    onpreview={() => store.previewOpened()}
    onreopen={() => {
      const query = withViewState(params, "normal").toString();
      globalThis.location.hash = `#/p/archive-sample${query ? `?${query}` : ""}`;
    }}
    onreview={() => (globalThis.location.hash = "#/p/review-queue-sample")}
  />
{/key}
