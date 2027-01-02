<!-- Hộp hỏi một cái tên: mục nhỏ mới, đổi tên mục nhỏ, lựa chọn mới (phiếu P-E31). -->
<script lang="ts">
  import { untrack } from "svelte";
  import { PendingOp } from "../../bridge/pending-op";
  import { t } from "../../i18n/translate";
  import TextField from "../../ui/basic/TextField.svelte";
  import { retyped } from "../../workspace/pending-form.svelte";
  import FormDialog from "./FormDialog.svelte";

  interface Props {
    title: string;
    label: string;
    confirm: string;
    initial?: string;
    onsubmit: (ops: PendingOp, name: string) => Promise<unknown>;
    onclosed: (saved: boolean) => void;
  }

  let {
    title,
    label,
    confirm,
    initial = "",
    onsubmit,
    onclosed,
  }: Props = $props();

  const ops = new PendingOp();
  let name = $state(untrack(() => initial));
  const next = $derived(name.trim());
</script>

<FormDialog
  {title}
  {confirm}
  disabled={next === "" || next === initial}
  dirty={retyped(name, initial)}
  conflict={t("wiki_edit.live.name_taken")}
  onsubmit={() => onsubmit(ops, next)}
  {onclosed}
>
  <TextField {label} bind:value={name} />
</FormDialog>
