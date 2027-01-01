import assert from "node:assert/strict";
import { test } from "node:test";
import {
  approvedDuplicateOf,
  differingWikiName,
  duplicateOf,
  fieldsOf,
} from "./terms.ts";

const row = (term_id, source_text, rest = {}) => ({
  term_id,
  source_text,
  target_text: "Old Six",
  note: null,
  status: "pending",
  profile_id: null,
  profile: null,
  ...rest,
});

test("duplicates ignore case but keep Vietnamese accents apart", () => {
  const terms = [row("a", "Lão Lục", { status: "rejected" })];
  assert.equal(duplicateOf(terms, " lão lục ", null)?.term_id, "a");
  assert.equal(
    duplicateOf(terms, "Lão Lục".normalize("NFD"), null)?.term_id,
    "a",
  );
  assert.equal(duplicateOf(terms, "Lao Luc", null), undefined);
  assert.equal(duplicateOf(terms, "Lão Lục", "a"), undefined);
  assert.equal(duplicateOf([row("b", "")], "  ", null), undefined);
});

test("P-F76 an approved duplicate is found behind a rejected one", () => {
  const terms = [
    row("a", "Lão Lục", { status: "rejected" }),
    row("b", "Lão Lục", { status: "approved" }),
  ];
  assert.equal(duplicateOf(terms, "lão lục", null)?.term_id, "a");
  assert.equal(approvedDuplicateOf(terms, "lão lục")?.term_id, "b");
  assert.equal(approvedDuplicateOf(terms.slice(0, 1), "lão lục"), undefined);
});

test("only the first Wiki name is compared", () => {
  const profile = (wiki_names) => ({ profile: { wiki_names } });
  assert.equal(
    differingWikiName(row("a", "x", profile(["Old Luc", "Old Six"]))),
    "Old Luc",
  );
  assert.equal(differingWikiName(row("a", "x", profile(["Old Six"]))), null);
  assert.equal(differingWikiName(row("a", "x", profile([]))), null);
  assert.equal(differingWikiName(row("a", "x")), null);
});

test("undo keeps the stored profile id, not the one it was merged into", () => {
  const term = row("a", "Ông Sáu", {
    profile_id: "old",
    profile: { profile_id: "new", wiki_names: [] },
  });
  const pair = { source_lang: "vi", target_lang: "en" };
  assert.equal(fieldsOf(term, pair).profile_id, "old");
});
