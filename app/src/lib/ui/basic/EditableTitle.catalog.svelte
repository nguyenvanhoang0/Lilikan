<!-- Ví dụ catalog của EditableTitle: tên lớn, tên trống, dòng danh sách, lưu lỗi lần đầu, kho chỉ đọc. -->
<script lang="ts">
  import { t } from "../../i18n/translate";
  import type { AppError } from "../../types/gen/AppError";
  import { ERROR_CODE, ERROR_RETRY } from "../../types/gen/codes";
  import EditableTitle from "./EditableTitle.svelte";

  let title = $state(t("ui.basic.editable_title.sample_story"));
  let empty = $state("");
  let row = $state(t("ui.basic.editable_title.sample_chapter"));
  let flaky = $state(t("ui.basic.editable_title.sample_retry"));
  let failed = false;

  async function saveFlaky(next: string) {
    await Promise.resolve();
    if (!failed) {
      failed = true;
      // eslint-disable-next-line @typescript-eslint/only-throw-error -- Ví dụ từ chối bằng AppError như bridge.
      throw {
        code: ERROR_CODE["db.busy"],
        retry: ERROR_RETRY["db.busy"],
        detail: null,
        fields: null,
      } satisfies AppError;
    }
    flaky = next;
  }

  function save(assign: (next: string) => void) {
    return (_opId: unknown, next: string) => {
      assign(next.trim());
      return Promise.resolve();
    };
  }
</script>

<div class="titles">
  <EditableTitle
    size="page"
    tag="p"
    value={title}
    untitled={t("ui.basic.editable_title.sample_untitled")}
    onsave={save((next: string) => (title = next))}
  />
  <EditableTitle
    size="heading"
    tag="p"
    value={empty}
    untitled={t("ui.basic.editable_title.sample_untitled")}
    onsave={save((next: string) => (empty = next))}
  />
  <EditableTitle
    value={row}
    untitled={t("ui.basic.editable_title.sample_untitled")}
    onsave={save((next: string) => (row = next))}
  >
    <span>{row || t("ui.basic.editable_title.sample_untitled")}</span>
  </EditableTitle>
  <EditableTitle
    value={flaky}
    untitled={t("ui.basic.editable_title.sample_untitled")}
    onsave={(_opId: unknown, next: string) => saveFlaky(next)}
  >
    <span>{flaky || t("ui.basic.editable_title.sample_untitled")}</span>
  </EditableTitle>
  <EditableTitle
    size="heading"
    tag="p"
    readOnly
    value={t("ui.basic.editable_title.sample_read_only")}
    untitled={t("ui.basic.editable_title.sample_untitled")}
    onsave={() => Promise.resolve()}
  />
</div>

<style>
  .titles {
    display: flex;
    flex-direction: column;
    gap: var(--space-4);
  }
</style>
