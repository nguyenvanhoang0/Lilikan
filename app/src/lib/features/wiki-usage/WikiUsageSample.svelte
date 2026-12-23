<!-- Nối màn hồ sơ đang dùng với kho mẫu (phiếu P-B67). Đổi biểu tượng, Lưu trữ và Bộ công cụ là màn của phiếu
     khác nên chưa mở gì. -->
<script lang="ts">
  import type { FeatureViewProps } from "../../shell/registry";
  import { viewState } from "../../shell/view-state";
  import { sampleStore } from "./sample";
  import type { ArchiveRequest, MergeRequest, RenameRequest } from "./usage";
  import WikiUsage from "./WikiUsage.svelte";

  let { params }: FeatureViewProps = $props();

  const store = $derived(sampleStore(viewState(params), params.get("case")));
  const profile = $derived(store.profile(params.get("id")));
  const id = $derived(profile.profile_id);
</script>

{#key `${params.get("state")}/${params.get("case")}/${params.get("id")}`}
  <WikiUsage
    {profile}
    preview={store.preview(id)}
    situation={store.situation}
    onpreview={() => store.previewOpened()}
    onrename={(request: RenameRequest) => store.rename(id, request)}
    onmerge={(request: MergeRequest) => store.merge(id, request)}
    onarchive={(request: ArchiveRequest) => store.archive(id, request)}
    onicon={() => {}}
    onviewarchive={() => {}}
    ontoolkit={() => {}}
    onretry={() => store.retry()}
  />
{/key}
