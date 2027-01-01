<!-- Hộp «Đổi tên» (phiếu P-E05; A20 mục 2). Lõi luôn giữ tên cũ và chưa thay chữ trong bản văn, nên hai ô chọn của
     bản thiết kế không có ở đây. -->
<script lang="ts">
  import { untrack } from "svelte";
  import { t } from "../../i18n/translate";
  import TextField from "../../ui/basic/TextField.svelte";
  import { isComposing } from "../../ui/overlay/keyboard";
  import { PendingOp } from "../../bridge/pending-op";
  import { retyped } from "../../workspace/pending-form.svelte";
  import ProfileDialog from "./ProfileDialog.svelte";
  import type { ProfileWriter } from "./profile-writer";

  interface Props {
    title: string;
    writer: ProfileWriter;
    onclosed: (unsure: boolean) => void;
  }

  let { title, writer, onclosed }: Props = $props();

  // Giữ tên lúc mở hộp: `title` đã là tên mới trước khi hộp đóng xong.
  const before = untrack(() => title);
  const target = untrack(() => writer);
  const ops = new PendingOp();
  let name = $state(before);
  let box: { submit(): Promise<void> };
  const next = $derived(name.trim());

  function onkeydown(event: KeyboardEvent): void {
    if (event.key !== "Enter" || isComposing(event)) return;
    event.preventDefault();
    void box.submit();
  }
</script>

<ProfileDialog
  bind:this={box}
  title={t("wiki_browse.rename.title", { name: before })}
  primary={t("wiki_browse.rename.submit")}
  close={t("wiki_browse.dialog.cancel")}
  disabled={next === "" || next === before}
  dirty={retyped(name, before)}
  onsubmit={() => target.rename(ops, next)}
  {onclosed}
>
  <!-- svelte-ignore a11y_no_static_element_interactions -->
  <div {onkeydown}>
    <TextField label={t("wiki_browse.rename.new_name")} bind:value={name} />
  </div>
  <p class="note">{t("wiki_browse.rename.hint")}</p>
</ProfileDialog>
