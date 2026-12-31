<script lang="ts">
  import { untrack } from "svelte";
  import { appCommands } from "../../bridge/app-commands";
  import ErrorState from "../../ui/basic/ErrorState.svelte";
  import type { WikiFilter } from "./browse";
  import WikiBrowse from "./WikiBrowse.svelte";
  import { session, typesOf, rowOf, profileHref, type ListData } from "./live";
  import type { FeatureViewProps } from "../../shell/registry";
  import { paintPart } from "../../shell/first-paint.svelte";

  let { params }: FeatureViewProps = $props();
  const commands = appCommands();
  const cache = $derived(session(commands));
  // Hàng phải có ngay lúc WikiBrowse gắn vào DOM để khôi phục focus và vị trí cuộn.
  let data = $derived(cache.data);
  let error = $derived(data?.retryError);
  const settle = paintPart(untrack(() => data !== null));
  let attempt = $state(0);
  const retry = () => attempt++;
  // Hồ sơ vừa ghi ở nơi khác, ví dụ Hoàn tác trong thông báo: đọc lại từ đầu để lượt đọc đang dở không vẽ bản cũ.
  $effect(() => {
    const { watchers } = cache;
    const watcher = { onread: retry };
    watchers.add(watcher);
    return () => watchers.delete(watcher);
  });
  const request = $derived({ cache, attempt, params });
  $effect(() => {
    const current = request.cache;
    let active = true;
    const valid = () => active && commands.vaultFolder() === current.folder;
    error = current.data?.retryError;

    // Chỉ công bố khi đã đọc hết, hoặc khi cần giữ phần đã đọc trước lỗi.
    async function load() {
      const batch: ListData = { rows: [], types: [] };
      let after: string | undefined;
      try {
        do {
          const page = await commands.wikiProfileList({ after, limit: 500 });
          if (!valid()) return;
          if (page.types) batch.types = typesOf(page.types);
          batch.rows.push(...page.items.map(rowOf));
          after = page.next;
        } while (after);
        settle(() => {
          if (valid()) data = current.data = batch;
        });
      } catch (reason) {
        if (!valid()) return;
        settle();
        // Quay lại cần cả hàng đã mở lẫn dải lỗi ngay khi gắn màn.
        // Không thay bản đầy đủ hoặc phần đã đọc dài hơn bằng một lô ngắn.
        if (
          batch.rows.length &&
          (!current.data ||
            (current.data.retryError &&
              batch.rows.length > current.data.rows.length))
        ) {
          data = current.data = { ...batch, retryError: reason };
        }
        error = reason;
      }
    }
    untrack(() => void load());
    return () => {
      active = false;
    };
  });
</script>

{#key cache}
  {#if error}<ErrorState {error} onretry={retry} />{/if}
  {#if data || !error}
    <WikiBrowse
      memory={cache.view}
      rows={data?.rows ?? []}
      types={data?.types ?? []}
      situation={!data
        ? "loading"
        : commands.readOnly()
          ? "read_only"
          : "normal"}
      partial={data?.retryError !== undefined}
      {profileHref}
      oncreate={(source: WikiFilter["source"]) =>
        commands.navigate({
          page: "feature",
          id: "wiki-new",
          params: new URLSearchParams(source === "shared" ? { source } : {}),
        })}
      onretry={retry}
    />
  {/if}
{/key}
