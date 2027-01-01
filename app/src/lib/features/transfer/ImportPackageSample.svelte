<!-- Nối màn nhập gói với dữ liệu mẫu (phiếu P-B85). -->
<script lang="ts">
  import { t } from "../../i18n/translate";
  import type { FeatureViewProps } from "../../shell/registry";
  import { viewState } from "../../shell/view-state";
  import ImportPackage from "./ImportPackage.svelte";
  import {
    importPreview,
    packageSize,
    runJob,
    sampleError,
    sampleErrorJob,
    stoppedJob,
  } from "./sample";
  import {
    importedKinds,
    keptTitles,
    kindSum,
    type ImportRequest,
    type ImportResult,
    type TransferJob,
  } from "./transfer";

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
  let closed = $state.raw<ImportResult | null>(null);
  let job = $derived<TransferJob | null>(
    sampleErrorJob(params.get("error"), title),
  );

  let request = $state.raw<ImportRequest | null>(null);
  const result = $derived<ImportResult | null>(
    job?.phase === "done" && request
      ? {
          copied: null,
          kinds: importedKinds(source, request),
          unresolved: [],
          kept: keptTitles(source, request),
        }
      : closed,
  );

  function start(next: ImportRequest): void {
    stop();
    request = next;
    closed = null;
    stop = runJob(
      title,
      packageSize(source),
      BATCH,
      kindSum(importedKinds(source, next)),
      (state) => (job = state),
    );
  }

  function cancel(): void {
    stop();
    if (job) job = stoppedJob(job);
  }

  function clear(): void {
    closed = null;
    job = null;
  }

  // Đóng thẻ của việc đã xong thì khung kết quả ở lại.
  function dismiss(): void {
    closed = result;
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
    {result}
    mapError={sampleError}
    onimport={start}
    onpick={clear}
    onrecheck={clear}
    oncancel={cancel}
    ondismiss={dismiss}
    onretry={() => (recovered = key)}
    {onback}
  />
{/key}
