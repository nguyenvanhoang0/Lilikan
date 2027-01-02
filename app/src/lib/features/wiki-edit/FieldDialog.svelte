<!-- Hộp «Tạo trường mới» (phiếu P-E31): tên, kiểu, và phần riêng của kiểu số hay lựa chọn. -->
<script lang="ts">
  import { PendingOp } from "../../bridge/pending-op";
  import { t } from "../../i18n/translate";
  import { foldVi } from "../../text/fold-vi";
  import type { WikiValueKind } from "../../types/gen/WikiValueKind";
  import TextField from "../../ui/basic/TextField.svelte";
  import Dropdown from "../../ui/overlay/Dropdown.svelte";
  import { retyped } from "../../workspace/pending-form.svelte";
  import type { NewField } from "./edit-session.svelte";
  import FormDialog from "./FormDialog.svelte";

  interface Props {
    onsubmit: (ops: PendingOp, field: NewField) => Promise<unknown>;
    onclosed: (saved: boolean) => void;
  }

  let { onsubmit, onclosed }: Props = $props();

  const KINDS: readonly WikiValueKind[] = [
    "text",
    "number",
    "date",
    "option",
    "ref",
  ];
  const ops = new PendingOp();
  let name = $state("");
  let kind = $state<string>("text");
  let unit = $state("");
  let choices = $state("");

  const field = $derived<NewField>({
    name: name.trim(),
    kind: KINDS.find((item) => item === kind) ?? "text",
    unit: kind === "number" ? unit.trim() || null : null,
    options:
      kind === "option"
        ? [
            ...new Set(
              choices.split(",").flatMap((choice) => choice.trim() || []),
            ),
          ]
        : [],
  });

  // Lõi so tên lựa chọn sau khi bỏ dấu, và báo cùng mã lỗi với trùng tên trường.
  const conflict = $derived.by(() => {
    const { options } = field;
    for (const [i, second] of options.entries()) {
      const first = options
        .slice(0, i)
        .find((other) => foldVi(other) === foldVi(second));
      if (first) return t("wiki_edit.live.options_alike", { first, second });
    }
    return t("wiki_edit.live.field_taken");
  });
</script>

<FormDialog
  title={t("wiki_edit.live.new_field")}
  confirm={t("wiki_edit.live.create")}
  disabled={field.name === ""}
  dirty={[name, unit, choices].some((text) => retyped(text))}
  {conflict}
  onsubmit={() => onsubmit(ops, field)}
  {onclosed}
>
  <TextField label={t("wiki_edit.live.field_name")} bind:value={name} />
  <Dropdown
    label={t("wiki_edit.live.field_kind")}
    options={KINDS.map((value) => ({
      value,
      label: t(`wiki_edit.live.kind.${value}`),
    }))}
    bind:value={kind}
  />
  {#if kind === "number"}
    <TextField label={t("wiki_edit.live.field_unit")} bind:value={unit} />
  {:else if kind === "option"}
    <TextField
      label={t("wiki_edit.live.field_options")}
      hint={t("wiki_edit.live.field_options_hint")}
      bind:value={choices}
    />
  {/if}
</FormDialog>
