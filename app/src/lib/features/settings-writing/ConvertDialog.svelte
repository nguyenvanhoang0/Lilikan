<!-- Hỏi lại trước khi Truyện thôi theo Thư viện (phiếu P-B78, A22 mục 3 «Chuyển thành bản riêng?»). -->
<script lang="ts">
  import { t } from "../../i18n/translate";
  import Button from "../../ui/basic/Button.svelte";
  import type { SetDialogHandle } from "./set-dialog";
  import SetDialog from "./SetDialog.svelte";

  interface Props {
    crumb: string;
    onclosed: (confirmed: boolean) => void;
  }

  let { crumb, onclosed }: Props = $props();

  let confirmed = false;
  let box: SetDialogHandle;
</script>

<SetDialog
  bind:this={box}
  title={t("settings_writing.own.title")}
  {crumb}
  onclosed={() => onclosed(confirmed)}
>
  <p tabindex="-1" data-focus>{t("settings_writing.own.text")}</p>
  {#snippet footer()}
    <Button
      label={t("settings_writing.own.cancel")}
      onclick={() => box.close()}
    />
    <Button
      label={t("settings_writing.own.confirm")}
      variant="primary"
      onclick={() => {
        confirmed = true;
        box.close();
      }}
    />
  {/snippet}
</SetDialog>

<style>
  p {
    margin: 0;
    outline: 0;
  }
</style>
