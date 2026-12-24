<!-- Nối trang Cài đặt với dữ liệu mẫu (phiếu P-B77). Chủ đề áp thử ngay; mục khác chỉ giữ trong bộ nhớ. -->
<script lang="ts">
  import type { FeatureViewProps } from "../../shell/registry";
  import { viewState } from "../../shell/view-state";
  import { SAMPLE_LICENSES, sampleQuery, sampleSession } from "./sample";
  import type { AppearanceValues } from "./settings";
  import SettingsGeneral from "./SettingsGeneral.svelte";
  import type { Bindings } from "./shortcuts";
  import { applyTheme } from "./theme";

  let { params, onback }: FeatureViewProps = $props();

  const situation = $derived(viewState(params));
  let appearance = $state.raw(sampleSession.appearance);
  let bindings = $state.raw(sampleSession.bindings);

  function changeAppearance(next: AppearanceValues) {
    if (next.theme !== appearance.theme) applyTheme(next.theme);
    appearance = next;
    sampleSession.appearance = next;
  }

  function changeBindings(next: Bindings) {
    bindings = next;
    sampleSession.bindings = next;
  }
</script>

{#key situation}
  <SettingsGeneral
    state={situation}
    initialQuery={sampleQuery(situation)}
    {appearance}
    {bindings}
    licenses={SAMPLE_LICENSES}
    onappearance={changeAppearance}
    onbindings={changeBindings}
    {onback}
  />
{/key}
