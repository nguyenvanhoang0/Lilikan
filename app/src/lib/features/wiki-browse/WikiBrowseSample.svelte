<!-- Nối danh sách hồ sơ với dữ liệu mẫu. Lệnh tạo thuộc P-B66 nên chưa làm gì. -->
<script lang="ts">
  import type { FeatureViewProps } from "../../shell/registry";
  import { viewState, withViewState } from "../../shell/view-state";
  import { SAMPLE_MANY_ROWS, SAMPLE_ROWS, SAMPLE_TYPES } from "./sample";
  import WikiBrowse from "./WikiBrowse.svelte";

  let { params }: FeatureViewProps = $props();

  const state = $derived(viewState(params));
  const rows = $derived(
    state === "first" ? [] : state === "many" ? SAMPLE_MANY_ROWS : SAMPLE_ROWS,
  );

  // Giữ tình huống khi mở hồ sơ, để kho chỉ đọc ở danh sách thì hồ sơ cũng chỉ đọc.
  const profileHref = (id: string) =>
    `#/p/wiki-profile-sample?${withViewState(new URLSearchParams({ id }), state)}`;
</script>

<WikiBrowse
  {rows}
  types={SAMPLE_TYPES}
  situation={state}
  {profileHref}
  oncreate={() => {}}
  onretry={() => {}}
/>
