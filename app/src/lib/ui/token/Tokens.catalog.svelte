<!-- Ví dụ catalog của token: màu, chữ, khoảng cách, bo góc, bóng và tờ giấy theo kiểu trình bày. -->
<script lang="ts">
  import { t } from "../../i18n/translate";

  const colors = [
    "bg",
    "paper",
    "text",
    "text_muted",
    "accent",
    "warm",
    "selected",
    "error",
    "rail",
  ] as const;

  const typeScale = [
    "page_title",
    "heading",
    "body",
    "secondary",
    "label",
  ] as const;

  const spaces = [1, 2, 3, 4, 5, 6, 7, 8] as const;

  const cssName = (key: string) => key.replaceAll("_", "-");
</script>

<div class="tokens">
  <section>
    <h3>{t("catalog.tokens.colors")}</h3>
    <ul class="swatches">
      {#each colors as key (key)}
        <li>
          <span
            class="chip"
            style:background={`var(--color-${cssName(key)})`}
            aria-hidden="true"
          ></span>
          <span>{t(`catalog.tokens.color.${key}`)}</span>
          <code>--color-{cssName(key)}</code>
        </li>
      {/each}
    </ul>
    <p class="pairs">
      <span class="on-accent">{t("catalog.tokens.on_accent")}</span>
      <span class="error">{t("catalog.tokens.error_sample")}</span>
      <span class="warm">{t("catalog.tokens.warm_sample")}</span>
    </p>
  </section>

  <section>
    <h3>{t("catalog.tokens.type")}</h3>
    <ul class="type">
      {#each typeScale as key (key)}
        <li
          style:font-size={`var(--font-size-${cssName(key)})`}
          style:line-height={`var(--line-height-${cssName(key)})`}
        >
          {t(`catalog.tokens.type_sample.${key}`)}
          <code>--font-size-{cssName(key)}</code>
        </li>
      {/each}
    </ul>
  </section>

  <section>
    <h3>{t("catalog.tokens.spacing")}</h3>
    <ul class="spaces">
      {#each spaces as step (step)}
        <li>
          <span class="bar" style:width={`var(--space-${step})`}></span>
          <code>--space-{step}</code>
        </li>
      {/each}
    </ul>
  </section>

  <section>
    <h3>{t("catalog.tokens.paper")}</h3>
    <div class="desk">
      <article class="paper">
        <p class="kicker">
          <span class="dash" aria-hidden="true"></span>
          {t("catalog.tokens.paper_kicker")}
        </p>
        <h4>{t("catalog.tokens.paper_title")}</h4>
        <p class="writing" lang="vi">{t("catalog.tokens.paper_body")}</p>
        <p class="writing mixed">{t("catalog.tokens.paper_mixed")}</p>
        <footer>
          <span>{t("catalog.tokens.paper_footer")}</span>
          <span>
            {t("catalog.tokens.paper_position", { current: 12, total: 31 })}
          </span>
        </footer>
      </article>
      <div class="overlay">{t("catalog.tokens.overlay")}</div>
    </div>
  </section>
</div>

<style>
  .tokens {
    display: flex;
    flex-direction: column;
    gap: var(--space-6);
  }

  h3 {
    margin: 0 0 var(--space-3);
    color: var(--color-text-muted);
    font-size: var(--font-size-label);
    line-height: var(--line-height-label);
    font-weight: var(--font-weight-strong);
    letter-spacing: var(--label-tracking);
    text-transform: uppercase;
  }

  ul {
    margin: 0;
    padding: 0;
    list-style: none;
  }

  code {
    color: var(--color-text-muted);
    font-size: var(--font-size-label);
  }

  .swatches {
    display: grid;
    grid-template-columns: repeat(
      auto-fill,
      minmax(calc(2 * var(--space-8)), 1fr)
    );
    gap: var(--space-3);
  }

  .swatches li {
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
  }

  .chip {
    height: var(--space-7);
    border: var(--border-width) solid var(--color-line);
    border-radius: var(--radius-control);
  }

  .pairs {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-3);
    margin: var(--space-4) 0 0;
  }

  .pairs span {
    display: inline-flex;
    align-items: center;
    height: var(--control-height);
    padding: 0 var(--space-3);
    border-radius: var(--radius-control);
  }

  .on-accent {
    background: var(--color-accent);
    color: var(--color-on-accent);
    font-weight: var(--font-weight-strong);
  }

  .error {
    background: var(--color-error-bg);
    color: var(--color-error);
    font-weight: var(--font-weight-strong);
  }

  .warm {
    color: var(--color-warm);
    border: var(--border-width) solid var(--color-line);
  }

  .type {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
  }

  .type li {
    display: flex;
    align-items: baseline;
    gap: var(--space-3);
  }

  .spaces {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
  }

  .spaces li {
    display: flex;
    align-items: center;
    gap: var(--space-3);
  }

  .bar {
    height: var(--space-3);
    background: var(--color-accent);
    border-radius: var(--radius-control);
  }

  .desk {
    display: flex;
    flex-wrap: wrap;
    align-items: flex-start;
    gap: var(--paper-gap);
    padding: var(--paper-gap);
    background: var(--color-bg);
    border: var(--border-width) dashed var(--color-line);
    border-radius: var(--radius-panel);
  }

  .paper {
    position: relative;
    flex: 1 1 calc(5 * var(--space-8));
    box-sizing: border-box;
    max-width: var(--paper-max-width);
    padding: var(--paper-padding);
    background: var(--color-paper);
    border: var(--border-width) solid var(--color-line);
    border-radius: var(--radius-paper);
    box-shadow: var(--shadow-paper);
  }

  .kicker {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    margin: 0 0 var(--space-2);
    color: var(--color-text-muted);
    font-size: var(--kicker-size);
    font-weight: var(--font-weight-strong);
    letter-spacing: var(--kicker-tracking);
    text-transform: uppercase;
  }

  .dash {
    width: var(--kicker-dash-width);
    height: var(--border-width);
    background: var(--color-warm);
  }

  h4 {
    margin: 0 0 var(--space-5);
    font-family: var(--font-writing);
    font-size: var(--paper-title-size);
    font-weight: var(--paper-title-weight);
    letter-spacing: var(--paper-title-tracking);
    line-height: normal;
  }

  .writing {
    max-width: var(--writing-measure);
    margin: 0 0 var(--space-4);
    font-family: var(--font-writing);
    font-size: var(--font-size-writing);
    line-height: var(--line-height-writing);
  }

  .mixed {
    color: var(--color-text-muted);
  }

  footer {
    display: flex;
    justify-content: space-between;
    gap: var(--space-3);
    margin-top: var(--space-6);
    padding-top: var(--space-3);
    border-top: var(--border-width) solid var(--color-line);
    color: var(--color-text-muted);
    font-family: var(--font-footer);
    font-size: var(--font-size-secondary);
    font-style: italic;
  }

  .overlay {
    flex: 0 1 calc(3 * var(--space-8));
    padding: var(--space-4);
    background: var(--color-paper);
    border: var(--border-width) solid var(--color-line);
    border-radius: var(--radius-panel);
    box-shadow: var(--shadow-overlay);
  }
</style>
