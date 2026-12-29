<!-- Nối trang hồ sơ với dữ liệu mẫu. Lệnh ghi thuộc P-B66, P-B67 nên chưa làm gì. -->
<script lang="ts">
  import type { FeatureViewProps } from "../../shell/registry";
  import { viewState, withViewState } from "../../shell/view-state";
  import { SAMPLE_SECTIONS, SAMPLE_TYPES, sampleProfile } from "./sample";
  import WikiProfile from "./WikiProfile.svelte";

  let { params, onback }: FeatureViewProps = $props();

  const state = $derived(viewState(params));
  const id = $derived(params.get("id"));

  const profileHref = (target: string) =>
    `#/p/wiki-profile-sample?${withViewState(new URLSearchParams({ id: target }), state)}`;
</script>

<!-- Từ hồ sơ đã gộp sang hồ sơ giữ lại, vỏ giữ nguyên màn: dựng lại để về đầu trang và gập mọi trích dẫn. -->
{#key id}
  <WikiProfile
    result={sampleProfile(id)}
    types={SAMPLE_TYPES}
    sections={SAMPLE_SECTIONS}
    situation={state}
    {profileHref}
    {onback}
    oncommand={() => {}}
    onadd={() => {}}
    onretry={() => {}}
  />
{/key}
