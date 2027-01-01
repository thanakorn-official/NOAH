import { expect, test } from "vitest";
import catalog from "../../src-tauri/src/catalog.json";
import { statueOf } from "./pictures";

test("every program of the catalogue has a statue of its own", () => {
  expect(catalog.filter(({ id }) => statueOf(id).of !== id).map(({ id }) => id)).toEqual([]);
});
