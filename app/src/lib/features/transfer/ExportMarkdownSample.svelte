<!-- Nối màn xuất Markdown với dữ liệu mẫu (phiếu P-B85). -->
<script lang="ts">
  import { t } from "../../i18n/translate";
  import type { FeatureViewProps } from "../../shell/registry";
  import { viewState } from "../../shell/view-state";
  import ExportMarkdown from "./ExportMarkdown.svelte";
  import {
    EXPORT_STORIES,
    exportName,
    exportResult,
    filesExist,
    PICKED_DIRECTORY,
    rememberExport,
    runJob,
    SAMPLE_DIRECTORY,
    SAMPLE_VOLUME_ID,
    sampleError,
    sampleErrorJob,
    stoppedJob,
  } from "./sample";
  import type { ExportRequest, ExportResult, TransferJob } from "./transfer";

  let { params, onback }: FeatureViewProps = $props();

  const BATCH = 10;
  const INITIAL = {
    story_id: EXPORT_STORIES[0]?.id ?? "",
    scope: "volume",
    entry_id: SAMPLE_VOLUME_ID,
  } as const;

  let stop = () => {};
  let last: ExportRequest | null = null;

  // Đổi địa chỉ là mở lại màn từ đầu.
  const key = $derived(params.toString());
  let recovered = $state<string | null>(null);
  const situation = $derived(recovered === key ? "normal" : viewState(params));
  let directory = $derived(
    viewState(params) === "first" ? null : SAMPLE_DIRECTORY,
  );
  let job = $derived<TransferJob | null>(
    sampleErrorJob(
      params.get("error"),
      t("studio.export.job_title", { title: "Quyển 2" }),
    ),
  );
  let result = $derived.by<ExportResult | null>(() => {
    void key;
    return null;
  });

  // Lượt đã gửi; tình huống `?error=` chưa có lượt nào thì lấy lựa chọn ban đầu.
  function sent(): ExportRequest {
    return (
      last ?? {
        ...INITIAL,
        include_archived: false,
        replace_existing: false,
        directory: directory ?? "",
      }
    );
  }

  function start(request: ExportRequest): void {
    stop();
    last = request;
    const title = t("studio.export.job_title", { title: exportName(request) });
    if (filesExist(request)) {
      job = sampleErrorJob("conflict.state.exists", title);
      return;
    }
    const done = exportResult(request);
    const total = done.files.length;
    stop = runJob(title, total, BATCH, total, (next) => {
      job = next;
      if (next.phase !== "done") return;
      rememberExport(request);
      result = done;
    });
  }

  function cancel(): void {
    stop();
    if (job) job = stoppedJob(job);
  }

  $effect(() => {
    void key;
    return () => stop();
  });
</script>

{#key key}
  <ExportMarkdown
    stories={EXPORT_STORIES}
    initial={INITIAL}
    {directory}
    {situation}
    {job}
    {result}
    mapError={sampleError}
    onexport={start}
    onrestart={() => start(sent())}
    onreplace={() => start({ ...sent(), replace_existing: true })}
    onpickdirectory={() => (directory = PICKED_DIRECTORY)}
    oncancel={cancel}
    ondismiss={() => (job = null)}
    onretry={() => (recovered = key)}
    {onback}
  />
{/key}
