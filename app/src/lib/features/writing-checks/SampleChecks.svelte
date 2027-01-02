<!-- Tính trên đoạn mẫu rồi nối mục Kiểm tra với kho mẫu (phiếu P-B98); hai màn mẫu dùng chung. -->
<script lang="ts">
  import { t } from "../../i18n/translate";
  import { showToast } from "../../shell/toast";
  import type { ViewState } from "../../shell/view-state";
  import { checkText, type CheckReport } from "./checks";
  import { checkLanguage, limitsFor } from "./limits";
  import {
    SAMPLE_GOAL,
    SAMPLE_REVIEW_COUNT,
    type CheckSample,
    type SampleDoc,
  } from "./sample";
  import type { CheckParagraph } from "./tokens";
  import { namedTexts, type WikiCandidate, type WikiEntry } from "./wiki";
  import type { ActiveWalk } from "./live-text";
  import WritingChecks from "./WritingChecks.svelte";

  interface Props {
    // Null khi editor chưa dựng xong.
    paragraphs: readonly CheckParagraph[] | null;
    sample: CheckSample;
    doc?: SampleDoc;
    lang?: string;
    situation: ViewState;
    showNotice?: boolean;
    ongo: (key: string, paragraphNos: readonly number[]) => void;
    // Kết quả đang hiện, để nơi dùng tìm chỗ cần tô.
    report?: CheckReport | null;
    active?: ActiveWalk;
    onstep?: (by: -1 | 1) => void;
    onclear?: () => void;
  }

  let {
    paragraphs,
    sample,
    doc = "chapter",
    lang = "vi",
    situation,
    showNotice = true,
    ongo,
    report = $bindable(null),
    active,
    onstep,
    onclear,
  }: Props = $props();

  const language = $derived(checkLanguage(lang));
  const inStory = $derived(doc !== "draft");
  // Bản thảo ngoài Truyện chỉ có hồ sơ Dùng chung, không có tên chờ gắn.
  const wiki = $derived(
    inStory ? sample.wiki : { ...sample.wiki, candidates: [] },
  );
  // Wiki tắt thì tên nhân vật vẫn không tính là từ lặp.
  const names = $derived(namedTexts(wiki));
  const current = $derived(
    paragraphs &&
      checkText({
        paragraphs,
        language,
        limits: language && limitsFor(language),
        names,
        dismissals: sample.book.dismissed,
        off: sample.book.off,
      }),
  );

  $effect.pre(() => {
    report = current;
  });

  function link(candidate: WikiCandidate, entry: WikiEntry): void {
    const { text } = candidate;
    sample.link(candidate.id);
    showToast({
      message: t("writing_checks.toast.linked", { text, name: entry.name }),
      onundo: () => {
        sample.unlink(candidate.id);
        showToast({ message: t("writing_checks.toast.link_undone", { text }) });
      },
    });
  }
</script>

<WritingChecks
  report={current}
  {language}
  place={inStory ? "chapter" : "draft"}
  {situation}
  book={sample.book}
  wiki={situation !== "off" ? wiki : null}
  goal={doc === "chapter" ? SAMPLE_GOAL : undefined}
  reviewCount={SAMPLE_REVIEW_COUNT}
  {showNotice}
  {ongo}
  {active}
  {onstep}
  {onclear}
  onopen={(entry: WikiEntry) =>
    showToast({
      message: t("writing_checks.toast.wiki", { name: entry.name }),
    })}
  onlink={link}
  onreview={() => (globalThis.location.hash = "#/p/review-queue-sample")}
/>
