<!-- Ví dụ catalog của ErrorState: một mã cho mỗi cách hiện của loi.toml và một giá trị ngoài danh mục. -->
<script lang="ts">
  import { t } from "../../i18n/translate";
  import type { AppError } from "../../types/gen/AppError";
  import { ERROR_CODE, ERROR_RETRY } from "../../types/gen/codes";
  import ErrorState from "./ErrorState.svelte";

  type Code = keyof typeof ERROR_CODE;

  const appError = (code: Code): AppError => ({
    code: ERROR_CODE[code],
    retry: ERROR_RETRY[code],
    detail: null,
    fields: null,
  });

  // inline, banner, toast (có thử lại), dialog: mỗi cách hiện một mã có thật trong danh mục.
  // Mã có khóa `loi.<code>` dùng câu mặc định; mã chưa có thì nơi gọi truyền câu theo ngữ cảnh.
  const samples: readonly { code: Code; message?: string }[] = [
    { code: "input.invalid" },
    {
      code: "vault.read_only",
      message: t("ui.basic.error_state.sample_read_only"),
    },
    { code: "db.busy", message: t("ui.basic.error_state.sample_message") },
    { code: "vault.not_found" },
  ];

  // Mã lạ và cờ thử lại sai: thành phần phải coi là internal.bug (MHT-03).
  const outside = {
    code: "db.unknown",
    retry: true,
    detail: null,
    fields: null,
  };
</script>

<ul class="samples">
  {#each samples as sample (sample.code)}
    <li data-error-sample={sample.code}>
      <code>{sample.code}</code>
      <ErrorState
        error={appError(sample.code)}
        message={sample.message}
        onretry={() => {}}
        ondetails={() => {}}
      />
    </li>
  {/each}
  <li data-error-sample="outside">
    <code>{t("ui.basic.error_state.sample_outside")}</code>
    <ErrorState error={outside} onretry={() => {}} />
  </li>
</ul>

<style>
  .samples {
    display: flex;
    flex-direction: column;
    gap: var(--space-4);
    margin: 0;
    padding: 0;
    list-style: none;
  }

  code {
    display: block;
    margin-block-end: var(--space-1);
    color: var(--color-text-muted);
    font-size: var(--font-size-label);
  }
</style>
