<!-- Nối trang so sánh với phiên bản mẫu (phiếu P-B82): `#/p/version-compare?before=<id>&after=<id>`, hoặc
     `?version=<id>` cho một khung chỉ đọc. `<id>` là mã phiên bản. -->
<script lang="ts">
  import { onDestroy } from "svelte";
  import type { FeatureViewProps } from "../../shell/registry";
  import { viewState } from "../../shell/view-state";
  import { buildPlaces, compareContents } from "./compare";
  import { setComparing } from "./return-focus";
  import { sampleVersions } from "./sample";
  import { tipContent, versionOf } from "./version-book";
  import VersionCompare from "./VersionCompare.svelte";

  let { params, onback }: FeatureViewProps = $props();

  const store = $derived(sampleVersions(params));
  const single = $derived(params.get("version"));
  const read = (id: string | null) => {
    const version = id === null ? undefined : versionOf(store.book.list, id);
    return (
      version && {
        version,
        content: tipContent(store.book, version.version_id),
      }
    );
  };
  const before = $derived(read(single ?? params.get("before")));
  const after = $derived(
    single === null ? read(params.get("after")) : undefined,
  );
  const places = $derived(
    before && after
      ? buildPlaces(
          compareContents(before.content, after.content),
          before.content,
          after.content,
        )
      : [],
  );

  setComparing(true);
  onDestroy(() => setComparing(false));
</script>

<VersionCompare
  situation={viewState(params)}
  {before}
  {after}
  comparing={single === null}
  {places}
  onclose={onback}
/>
