<!-- Hộp «Nhãn» của hồ sơ (phiếu P-E05; A15 mục 1). Nhãn đã ẩn chỉ hiện khi hồ sơ đang mang. -->
<script lang="ts">
  import { untrack } from "svelte";
  import { t } from "../../i18n/translate";
  import type { WikiProfileGetRes } from "../../types/gen/WikiProfileGetRes";
  import { PendingOp } from "../../bridge/pending-op";
  import ProfileDialog from "./ProfileDialog.svelte";
  import type { ProfileWriter } from "./profile-writer";
  import TypeChecks from "./TypeChecks.svelte";

  interface Props {
    profile: WikiProfileGetRes;
    writer: ProfileWriter;
    onclosed: (unsure: boolean) => void;
  }

  let { profile, writer, onclosed }: Props = $props();

  const { title, types, type_codes } = untrack(() => profile);
  const target = untrack(() => writer);
  const ops = new PendingOp();
  const offered = types.filter(
    ({ code, hidden }) => !hidden || type_codes.includes(code),
  );
  let chosen = $state.raw<readonly string[]>(type_codes);
  const changed = $derived(chosen.join() !== type_codes.join());

  async function save(): Promise<void> {
    const codes = [...chosen];
    await target.write(ops, codes.join(), (commands, op_id) =>
      commands.wikiProfileTypesSet({
        op_id,
        profile_id: target.id,
        type_codes: codes,
      }),
    );
  }
</script>

<ProfileDialog
  title={t("wiki_browse.types.title", { name: title })}
  primary={t("wiki_browse.types.submit")}
  close={t("wiki_browse.dialog.cancel")}
  disabled={!changed}
  onsubmit={save}
  {onclosed}
>
  <TypeChecks
    legend={t("wiki_browse.types.legend")}
    types={offered}
    {chosen}
    onchange={(codes: string[]) => (chosen = codes)}
  />
</ProfileDialog>
