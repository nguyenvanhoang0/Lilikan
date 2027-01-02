<!-- Hộp hỏi khi đóng cửa sổ giữa lúc đang xuất gói Truyện (phiếu P-C50): dừng lượt xuất rồi đóng, hoặc ở lại. Lượt xuất
     chỉ dừng khi cửa sổ thật sự đóng, nên câu hỏi khác giữ cửa sổ lại thì gói vẫn ghi tiếp. -->
<script lang="ts">
  import { onMount, tick } from "svelte";
  import { appCommands } from "../lib/bridge/app-commands";
  import { exportSession } from "../lib/features/transfer/export-session";
  import { t } from "../lib/i18n/translate";
  import Button from "../lib/ui/basic/Button.svelte";
  import Dialog from "../lib/ui/overlay/Dialog.svelte";
  import {
    cancelWindowClose,
    onWorkAsked,
    stopWorkAndClose,
  } from "../lib/workspace/writing-session";

  interface Props {
    // Mọi màn đã lưu xong và lượt xuất đã dừng.
    onclosed: () => void;
  }

  let { onclosed }: Props = $props();

  const session = exportSession(appCommands());
  // Hộp chỉ dựng từ lần hỏi đầu, như `LeaveQuestion`; sau đó giữ lại để khi đóng còn trả focus về chỗ cũ.
  let needed = $state(false);
  let open = $state(false);
  let stayButton = $state<HTMLSpanElement>();

  onMount(() =>
    onWorkAsked({
      running: () => (session.hasPackage ? session.packageRunning() : null),
      ask,
      stop: () => session.stopPackage(),
    }),
  );

  // Mở thì focus vào nút chính, để Enter là ở lại. Hộp đang mở thì chỉ đưa focus về hộp.
  function ask(): void {
    needed = open = true;
    void tick().then(() => stayButton?.querySelector("button")?.focus());
  }

  function stay(): void {
    open = false;
    cancelWindowClose();
  }

  async function stop(): Promise<void> {
    open = false;
    if (await stopWorkAndClose()) onclosed();
  }
</script>

{#if needed}
  <Dialog bind:open title={t("transfer.close.title")} oncancel={stay}>
    <p>{t("transfer.close.note")}</p>
    {#snippet footer()}
      <Button label={t("transfer.close.stop")} onclick={() => void stop()} />
      <span bind:this={stayButton}>
        <Button
          variant="primary"
          label={t("studio.close.stay")}
          onclick={stay}
        />
      </span>
    {/snippet}
  </Dialog>
{/if}
