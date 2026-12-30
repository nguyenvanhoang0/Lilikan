<!-- Hộp hỏi trước khi Lưu trữ hồ sơ (phiếu P-E05; A20 mục 2). Lõi chưa trả số chỗ dùng nên hộp không ghi số. -->
<script lang="ts">
  import { untrack } from "svelte";
  import { t } from "../../i18n/translate";
  import { PendingOp } from "../../bridge/pending-op";
  import ProfileDialog from "./ProfileDialog.svelte";
  import type { ProfileWriter } from "./profile-writer";

  interface Props {
    title: string;
    writer: ProfileWriter;
    onclosed: (unsure: boolean) => void;
  }

  let { title, writer, onclosed }: Props = $props();

  const target = untrack(() => writer);
  const ops = new PendingOp();
</script>

<ProfileDialog
  title={t("wiki_browse.archive.title", { name: title })}
  primary={t("wiki_browse.archive.submit")}
  close={t("wiki_browse.dialog.cancel")}
  onsubmit={() => target.archive(ops)}
  {onclosed}
>
  <p>{t("wiki_browse.archive.body")}</p>
</ProfileDialog>
