<!-- Nối màn Bộ lịch với lịch mẫu (phiếu P-E22), xem ở `#/p/calendar`. `?case=greg` là Truyện dùng lịch Gregory. -->
<script lang="ts">
  import { t } from "../../i18n/translate";
  import type { FeatureViewProps } from "../../shell/registry";
  import { showToast } from "../../shell/toast";
  import { viewState } from "../../shell/view-state";
  import { findLevel, type BasicEdit, type TemplateCode } from "./calendar";
  import CalendarPage from "./CalendarPage.svelte";
  import { templateName } from "./labels";
  import {
    readPosition,
    SAMPLE_POINTS,
    sampleStore,
    START_SCENE,
    STORY_TITLE,
    templatePosition,
  } from "./sample";

  let { params, onback }: FeatureViewProps = $props();

  const situation = $derived(viewState(params));
  const store = $derived(sampleStore(params, situation));

  // Ghi xong thì báo kèm Hoàn tác về đúng lịch trước lượt sửa.
  function announce(message: string, before: typeof store.calendar): void {
    const target = store;
    showToast({
      message,
      onundo: () => {
        target.put(before);
        showToast({ message: t("calendar.toast.undone") });
      },
    });
  }

  function save(edit: BasicEdit) {
    const before = store.calendar;
    const errors = store.edit(edit);
    if (before && errors.length === 0) {
      const level =
        "level_id" in edit ? findLevel(before, edit.level_id)?.name : undefined;
      announce(
        t(`calendar.toast.${edit.kind}`, level ? { level } : undefined),
        before,
      );
    }
    return errors;
  }

  function create(code: TemplateCode): void {
    const name = templateName(code);
    store.create(code, name);
    announce(t("calendar.toast.created", { name }), null);
  }

  function rebuild(code: TemplateCode): void {
    const before = store.calendar;
    const name = templateName(code);
    if (store.rebuild(code))
      announce(t("calendar.toast.rebuilt", { name }), before);
    else showToast({ message: t("calendar.toast.same_template", { name }) });
  }
</script>

<CalendarPage
  story={STORY_TITLE}
  calendar={store.calendar}
  points={SAMPLE_POINTS}
  start={START_SCENE}
  {situation}
  read={readPosition}
  example={templatePosition}
  onedit={save}
  oncreate={create}
  onrebuild={rebuild}
  {onback}
/>
