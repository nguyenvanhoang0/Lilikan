// Đọc hết danh sách Truyện trên Kệ, bỏ Truyện trùng khi Kệ đổi giữa hai trang (phiếu P-C43, hàng 7).
import assert from "node:assert/strict";
import { test } from "node:test";
import { readShelfStories } from "./shelf-pages.ts";

const story = (story_id) => ({ story_id, title: story_id });
const ids = ({ stories }) => stories.map(({ story_id }) => story_id);

function shelf(...pages) {
  const asked = [];
  const read = (req) => {
    asked.push(req);
    const stories = pages[asked.length - 1];
    return Promise.resolve(
      stories && {
        library_id: "library",
        stories: stories.map(story),
        total_stories: 4,
      },
    );
  };
  return { asked, read };
}

test("a story that moves between two pages is listed once", async () => {
  // Truyện «b» vừa được sửa nên lùi sang trang sau.
  const { asked, read } = shelf(["a", "b"], ["b", "c"]);
  const all = await readShelfStories(read, "title_asc");
  assert.deepEqual(ids(all), ["a", "b", "c"]);
  assert.equal(all.library_id, "library");
  assert.deepEqual(
    asked.map(({ offset, sort }) => [offset, sort]),
    [
      [0, "title_asc"],
      [2, "title_asc"],
    ],
  );
});

test("an empty page ends the reading", async () => {
  const { asked, read } = shelf(["a"], []);
  assert.deepEqual(ids(await readShelfStories(read)), ["a"]);
  assert.equal(asked.length, 2);
});

test("a page the caller could not read keeps what came before", async () => {
  const pages = shelf(["a", "b"]);
  const read = async (req) => (await pages.read(req)) ?? null;
  assert.deepEqual(ids(await readShelfStories(read)), ["a", "b"]);
});
