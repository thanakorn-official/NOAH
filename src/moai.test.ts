import { drawMoai, MOAIS } from "@noah/ui";
import { expect, test } from "vitest";
import catalog from "../src-tauri/src/catalog.json";

test("every program in the catalogue has a moai of its own", () => {
  const programs: { id: string }[] = catalog;
  expect(programs.map(({ id }) => id).filter((id) => !MOAIS.some((name) => name === id))).toEqual([]);
});

test("every picture uses only the shades it defines", () => {
  for (const name of MOAIS) for (const near of [false, true]) {
    const svg = drawMoai(name, { near });
    const defined = [...svg.matchAll(/clipPath id="(\w+)"/g)].map(([, id]) => id);
    const used = [...svg.matchAll(/url\(#(\w+)\)/g)].map(([, id]) => id);
    expect(new Set(defined).size, name).toBe(defined.length);
    expect(used, name).toEqual(defined);
  }
});
