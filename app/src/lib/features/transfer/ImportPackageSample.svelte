<!-- Nối màn nhập gói với dữ liệu mẫu (phiếu P-B85). -->
<script lang="ts">
  import { t } from "../../i18n/translate";
  import type { FeatureViewProps } from "../../shell/registry";
  import { viewState } from "../../shell/view-state";
  import ImportPackage from "./ImportPackage.svelte";
  import {
    importedCount,
    importPreview,
    packageSize,
    runJob,
    sampleError,
    sampleErrorJob,
    stoppedJob,
  } from "./sample";
  import type { ImportRequest, TransferJob } from "./transfer";

  let { params, onback }: FeatureViewProps = $props();

  const BATCH = 40;

  let stop = () => {};

  // Đổi địa chỉ là mở lại màn từ đầu.
  const key = $derived(params.toString());
  let recovered = $state<string | null>(null);
  const situation = $derived(recovered === key ? "normal" : viewState(params));
  const source = $derived(importPreview(situation, params.get("case")));
  const title = $derived(
    t("transfer.import.job_title", { file: source.file_name }),
  );
  let job = $derived<TransferJob | null>(
    sampleErrorJob(params.get("error"), title),
  );

  function start(request: ImportRequest): void {
    stop();
    stop = runJob(
      title,
      packageSize(source),
      BATCH,
      importedCount(source, request),
      (next) => (job = next),
    );
  }

  function cancel(): void {
    stop();
    if (job) job = stoppedJob(job);
  }

  function clear(): void {
    job = null;
  }

  $effect(() => {
    void key;
    return () => stop();
  });
</script>

{#key key}
  <ImportPackage
    preview={situation === "loading" ? null : source}
    {situation}
    {job}
    mapError={sampleError}
    onimport={start}
    onpick={clear}
    onrecheck={clear}
    oncancel={cancel}
    ondismiss={clear}
    onretry={() => (recovered = key)}
    {onback}
  />
{/key}
