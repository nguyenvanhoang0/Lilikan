<!-- Nhóm Soạn thảo của kho đang mở: nay chỉ có dòng «Khôi phục tab khi mở lại» (A0, khối Tab và khung soạn thảo; phiếu
     P-E68). -->
<script lang="ts">
  import { t } from "../../i18n/translate";
  import Switch from "../../ui/basic/Switch.svelte";
  import SettingRow from "./SettingRow.svelte";
  import type { AppearanceValues } from "./settings";

  interface Props {
    values: AppearanceValues;
    disabled: boolean;
    onchange: (values: AppearanceValues) => void;
  }

  let { values, disabled, onchange }: Props = $props();
</script>

<section class="block">
  <h3>{t("settings_general.look.block.frames")}</h3>
  <SettingRow
    id="restore_tabs"
    label={t("settings_general.write.restore_tabs")}
    description={t("settings_general.write.restore_tabs.description")}
  >
    <Switch
      label={t("settings_general.write.restore_tabs")}
      hideLabel
      checked={values.restoreTabs}
      {disabled}
      onchange={(restoreTabs: boolean) => onchange({ ...values, restoreTabs })}
    />
  </SettingRow>
</section>
