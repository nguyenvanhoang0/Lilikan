<!-- Nối màn nhập gói với kho đang mở (phiếu P-E28): gói, lựa chọn và việc nền ở `ImportSession`. -->
<script lang="ts">
  import { onMount, tick } from "svelte";
  import { appCommands } from "../../bridge/app-commands";
  import { t } from "../../i18n/translate";
  import type { FeatureViewProps } from "../../shell/registry";
  import type { AppError } from "../../types/gen/AppError";
  import type { VaultImportSource } from "../../types/gen/VaultImportSource";
  import { importSession } from "./import-session";
  import ImportPackage from "./ImportPackage.svelte";
  import ImportStart from "./ImportStart.svelte";
  import type { ImportForm, ImportRequest, TransferError } from "./transfer";

  let { onback }: FeatureViewProps = $props();

  const app = appCommands();
  const session = importSession(app);
  const work = $derived(session.state);

  // Bảng lỗi chung viết cho nơi lưu gói; ở màn này chỗ đầy là ổ của kho, còn thứ chọn lại là gói.
  function importError(error: AppError): TransferError {
    if (error.code === "io.disk_full" || error.code === "db.disk_full")
      return {
        message: t("transfer.import.disk_full"),
        action: "retry",
        label: t("settings.job.restart"),
      };
    const advice = app.backupError(error);
    return advice.action === "choose"
      ? { ...advice, label: t("settings.restore.choose_other") }
      : advice;
  }

  let frame: HTMLDivElement;
  const stage = $derived(
    work.preview ?? work.error ?? (work.checking || work.found),
  );
  let shown: unknown = null;

  // Nút vừa bấm biến mất khi khung đổi: đưa focus tới tiêu đề của khung mới.
  $effect(() => {
    const next = stage;
    const first = shown === null;
    if (next === shown) return;
    shown = next;
    if (first) return;
    void tick().then(() =>
      frame?.querySelector<HTMLElement>("h1[tabindex]")?.focus(),
    );
  });

  onMount(() => {
    session.enter();
    return () => session.leave();
  });
</script>

<div bind:this={frame}>
  {#if work.checking || work.preview}
    {#key work.preview}
      <ImportPackage
        preview={work.preview}
        situation={app.readOnly() ? "read_only" : "normal"}
        job={work.job}
        result={work.result}
        initial={work.form}
        mapError={importError}
        onimport={(request: ImportRequest, form: ImportForm) =>
          session.start(request, form)}
        onpick={() => session.pickAgain()}
        onrecheck={() => session.recheck()}
        oncancel={() => void session.cancel()}
        ondismiss={() => session.dismiss()}
        onretry={() => undefined}
        {onback}
      />
    {/key}
  {:else}
    <ImportStart
      error={work.error}
      found={work.found}
      readOnly={app.readOnly()}
      mapError={importError}
      onpick={(source: VaultImportSource) => session.pick(source)}
      onchoose={(path: string) => session.choose(path)}
      {onback}
    />
  {/if}
</div>
