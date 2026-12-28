<!-- Mục Kiểm tra trên Chương 12 mẫu (phiếu P-B98), xem ở `#/p/writing-checks` và ở ray của `#/p/tool-rail`. Ở đây
     không có bản văn đi kèm nên bấm dòng chỉ báo chỗ; xem tô chữ ở `#/p/writing-checks-page`. -->
<script lang="ts">
  import { t } from "../../i18n/translate";
  import type { FeatureViewProps } from "../../shell/registry";
  import { showToast } from "../../shell/toast";
  import { viewState } from "../../shell/view-state";
  import { paragraphList } from "./labels";
  import { checkSample, sampleParagraphs } from "./sample";
  import SampleChecks from "./SampleChecks.svelte";

  let { params }: FeatureViewProps = $props();

  const situation = $derived(viewState(params));
</script>

<SampleChecks
  paragraphs={sampleParagraphs(situation)}
  sample={checkSample("chapter")}
  {situation}
  ongo={(_key: string, paragraphNos: readonly number[]) =>
    showToast({
      message: t("writing_checks.toast.place", {
        paragraphs: paragraphList(paragraphNos),
      }),
    })}
/>
