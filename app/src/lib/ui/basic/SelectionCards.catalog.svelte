<script lang="ts">
  import { t } from "../../i18n/translate";
  import SelectionCards from "./SelectionCards.svelte";

  let value = $state("first");
  const cards = [
    {
      id: "first",
      title: t("settings.restore.option", {
        title: "20:10, 12/12/2026",
        description: t("settings.restore.point", { point: 412 }),
      }),
      description: t("settings.restore.included"),
    },
    {
      id: "second",
      title: t("settings.restore.option", {
        title: "18:02, 05/12/2026",
        description: t("settings.restore.point", { point: 355 }),
      }),
      description: t("settings.restore.excluded"),
    },
  ];
</script>

<SelectionCards label={t("settings.restore.generation")} {cards} bind:value />
