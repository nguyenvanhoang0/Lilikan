<!-- Dòng «Nguồn» ở đầu hồ sơ: đoạn văn và ý tưởng mà tác giả đã gắn cho cả hồ sơ (phiếu P-K20).
     Nguồn của từng trường do P-F53 hiện cạnh trường. -->
<script lang="ts">
  import { appCommands } from "../../bridge/app-commands";
  import { t } from "../../i18n/translate";
  import type { WikiCitationListRes } from "../../types/gen/WikiCitationListRes";
  import { sourceLines } from "./sources";

  interface Props {
    profileId: string;
    // Truyện của hồ sơ. Nguồn ở Truyện khác ghi thêm tên Truyện; hồ sơ Dùng chung thì luôn ghi.
    storyId: string | null;
    // Đổi thì đọc lại.
    revision: unknown;
    // Ở khung bên của Soạn thảo thì chỉ đọc: bấm sẽ đổi mất bài đang viết.
    linked: boolean;
  }

  let { profileId, storyId, revision, linked }: Props = $props();
  const commands = appCommands();
  let found = $state.raw<WikiCitationListRes>();
  let failed = $state(false);
  let attempt = $state(0);

  $effect(() => {
    void [revision, attempt];
    let active = true;
    const profile_id = profileId;
    commands.wikiCitationList({ profile_id }).then(
      (result) => {
        if (!active) return;
        found = result;
        failed = false;
      },
      () => {
        if (active) failed = true;
      },
    );
    return () => {
      active = false;
    };
  });

  const lines = $derived(found ? sourceLines(found, storyId) : []);
</script>

{#if failed}
  <p class="sources" role="status">
    {t("wiki_browse.sources.failed")}
    <button type="button" onclick={() => attempt++}>
      {t("wiki_browse.sources.retry")}
    </button>
  </p>
{:else if lines.length > 0}
  <p class="sources">
    {t("wiki_browse.sources.label")}
    {#each lines as line, index (line.id)}
      {index > 0 ? " · " : ""}{#if line.target && linked}
        {@const { target } = line}
        <button
          type="button"
          title={line.excerpt}
          onclick={() => commands.navigate({ page: "studio", target })}
        >
          {line.text}
        </button>
      {:else}<span title={line.excerpt}>{line.text}</span>{/if}
    {/each}
  </p>
{/if}

<style>
  .sources {
    margin: 0;
    color: var(--color-text-muted);
    overflow-wrap: anywhere;
  }
  button {
    padding: 0;
    border: 0;
    background: none;
    color: var(--color-accent);
    font: inherit;
    text-align: start;
    text-decoration: underline;
    cursor: pointer;
  }
  button:focus-visible {
    outline: var(--focus-ring-width) solid var(--color-focus);
    outline-offset: var(--focus-ring-width);
  }
</style>
