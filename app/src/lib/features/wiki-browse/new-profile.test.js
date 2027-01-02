// Nơi chọn cho hồ sơ mới (phiếu P-C48, ca 4).
import assert from "node:assert/strict";
import { after, before, test } from "node:test";
import { createTestServer } from "../../../../tests/support/vite-server.js";

let server;
let readScopes;

before(async () => {
  server = await createTestServer();
  ({ readScopes } = await server.ssrLoadModule(
    "/src/lib/features/wiki-browse/new-profile.ts",
  ));
});
after(() => server.close());

test("a story that moves between two pages is offered once", async () => {
  // Truyện «b» vừa được sửa nên lùi sang trang sau.
  const pages = [
    ["a", "b"],
    ["b", "c"],
  ];
  const commands = {
    libShelfList: async () => ({
      library_id: "library",
      library_context_id: "library-main",
      stories: pages.shift().map((id) => ({ story_id: id, title: id })),
      total_stories: 4,
    }),
    edResumeGet: async () => ({ point: null }),
  };
  const { options, initial, libraryId } = await readScopes(commands, false);
  assert.deepEqual(
    options.map(({ value }) => value),
    ["library", "a", "b", "c"],
  );
  assert.equal(initial, "a");
  assert.equal(libraryId, "library");
});
