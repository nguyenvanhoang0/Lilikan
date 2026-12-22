<!-- Tab Timeline của bản mẫu; P-B70 làm màn thật (phiếu P-B63). -->
<script lang="ts">
  import PagePlaceholder from "./PagePlaceholder.svelte";
  import type { StudioViewProps } from "./sources";

  let { params }: StudioViewProps = $props();
</script>

<div data-params={params.toString()}>
  <PagePlaceholder titleKey="studio_tabs.page.timeline" />
</div>
