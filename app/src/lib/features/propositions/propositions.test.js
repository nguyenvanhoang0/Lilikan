// Bảng tính sẵn khớp lượt của bản mẫu, và quy tắc xếp cột (phiếu P-E21).
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import test from "node:test";
import {
  columnGroups,
  columnsOf,
  insertTurn,
  questionKey,
} from "./propositions.ts";
import {
  POT,
  POT_EVIDENCE,
  POT_PRETEND,
  PROPOSITIONS,
  SCENES,
  workspaceStory,
} from "./sample-story.ts";
import { storedTable } from "./sample-tables.ts";

const workspace = workspaceStory(
  JSON.parse(
    readFileSync(
      new URL("../../samples/workspace.json", import.meta.url),
      "utf8",
    ),
  ),
);

test("every sample proposition has a table for exactly its turns", () => {
  for (const { proposition_id, turns, participants } of [
    ...workspace.propositions,
    ...PROPOSITIONS,
  ]) {
    const table = storedTable(proposition_id, "base");
    assert.ok(table, proposition_id);
    assert.deepEqual(
      table.steps.flatMap(({ turn_id }) => turn_id ?? []),
      turns.map(({ turn_id }) => turn_id),
    );
    assert.deepEqual(table.people.slice(0, participants.length), participants);
    assert.equal(table.people.at(-1), "reader");
    for (const { cells } of table.steps) {
      assert.equal(cells.length, table.people.length);
      assert.ok(cells.every((cell) => cell?.verdict));
    }
  }
});

test("the pot has sixteen different tables", () => {
  const seen = new Set();
  for (let mask = 0; mask < 16; mask += 1) {
    const variant =
      ["no_pretend", "no_evidence", "extra", "dung"]
        .filter((_, bit) => mask & (1 << bit))
        .join("+") || "base";
    const table = storedTable(POT, variant, "added");
    assert.ok(table, variant);
    const ids = table.steps.map(({ turn_id }) => turn_id);
    assert.equal(ids.includes(POT_PRETEND), !variant.includes("no_pretend"));
    assert.equal(ids.includes(POT_EVIDENCE), !variant.includes("no_evidence"));
    assert.equal(ids.at(-1) === "added", variant.includes("extra"));
    seen.add(JSON.stringify(table));
  }
  assert.equal(seen.size, 16);
});

test("columns of one place share a group, by scene or by chapter", () => {
  const pot = PROPOSITIONS.find((item) => item.proposition_id === POT);
  const columns = columnsOf(
    { ...pot, table: storedTable(POT, "base") },
    SCENES,
  );
  assert.deepEqual(
    columnGroups(columns, false).map((group) => group.columns.length),
    [1, 1, 1, 1, 1, 2],
  );
  assert.deepEqual(
    columnGroups(columns, true).map((group) => group.columns.length),
    [4, 3],
  );
});

test("a turn goes after the others of its scene", () => {
  const pot = PROPOSITIONS.find((item) => item.proposition_id === POT);
  const at = (label) => {
    const turn = { ...pot.turns[0], turn_id: "new" };
    const scene_id = `sample-scene-${label}`;
    return insertTurn(pot.turns, { ...turn, scene_id }, SCENES).findIndex(
      ({ turn_id }) => turn_id === "new",
    );
  };
  assert.deepEqual(
    ["20.2", "20.4", "20.10", "22.2", "22.3"].map(at),
    [0, 2, 4, 7, 7],
  );
});

test("questions compare like the core does", () => {
  const key = questionKey("Ai làm vỡ chậu cây?");
  assert.equal(questionKey("  ai  LÀM vỡ chậu cây ?! "), key);
  assert.equal(questionKey("Ai làm vỡ chậu cây".normalize("NFD")), key);
  assert.notEqual(questionKey("Ai lam vo chau cay"), key);
  assert.equal(questionKey(" ?! "), "");
});
