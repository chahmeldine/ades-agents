// Le réseau des Spaces : rien ne se recouvre, tout reste dans le cadre, et chaque mission suit sa route.
import { expect, test } from "vitest";
import { spaceNamed } from "../proto/types";
import { along, height, layout, letters, moves, place, routes, shown, touch, walk, wires, type Mission } from "../proto/network";
const spaces = (n: number) => Array.from({ length: n }, (_, i) => ({ k: `s${i}`, title: i % 3 ? "Les couleurs Luciole" : "Image", type: i ? "Communication" : "Knowledge" }));
const mission = (over: Partial<Mission>): Mission => ({ id: 1, space: "a", task: "t", who: "", state: "", key: "done", when: "", from: [], open: () => {}, ...over });

test.each([340, 560, 620, 700, 940])("aucun cube ne touche un autre, sur %i de large", (W) => {
  for (let n = 1; n <= 14; n++) {
    const H = height(W, n);
    const p = layout(spaces(n), "s0", W, H);
    expect(p.length).toBe(n);
    expect([p[0]!.k, p[0]!.x]).toEqual(["s0", W / 2]);
    for (const a of p) {
      expect(a.x - a.w / 2 >= 0 && a.x + a.w / 2 <= W && a.y - a.s - a.top >= 0 && a.y + a.s <= H, `${n} ${a.k}`).toBe(true);
      for (const b of p) if (a !== b) expect(touch(a, b), `${n} : ${a.k} sur ${b.k}`).toBe(false);
    }
  }
});
test("une mission va au Space qui porte son nom, même s'il n'a jamais été renommé", () => {
  const names = { "p|coding": "La vitrine", "p|image~1": "3D", "autre|x": "Movie" }, ids = ["3d~2", "movie~3", "coding"];
  expect([spaceNamed("p", "La vitrine", names, ids), spaceNamed("p", "Movie", names, ids), spaceNamed("p", "3D", names, ids), spaceNamed("p", "3D", {}, ids), spaceNamed("p", "Coding", names, ids)]).toEqual(["coding", "movie~3", "image~1", "3d~2", undefined]);
});
test("un projet sans Space ne casse rien", () => expect(layout([], "", 700, 470)).toEqual([]));
test("montre ce qui est en cours d'abord, et une mission répétée une seule fois", () => {
  const list = [mission({ id: 1 }), mission({ id: 2 }), mission({ id: 3, key: "wait" }), mission({ id: 4, space: "parti" }), mission({ id: 5, task: "autre" })];
  expect(shown(list, ["a"]).map((m) => m.id)).toEqual([3, 1, 5]);
  expect(shown(list, ["a"], 2).map((m) => m.id)).toEqual([3, 1]);
});
test("tous les Spaces se tiennent : au centre et entre voisins, les vrais échanges en plus, avec leur sens", () => {
  const w = wires(["k", "a", "b", "c", "d"], "k", [{ from: "a", to: "c" }, { from: "c", to: "a" }, { from: "b", to: "k" }, { from: "a", to: "parti" }]);
  expect(w.map((x) => `${x.a}${x.b}${x.both ? "<>" : x.real ? ">" : ""}`).sort()).toEqual(["ab", "ac<>", "ak", "bc", "bk>", "cd", "ck", "da", "dk"]);
  expect(wires(["k", "a"], "k", []).length).toBe(1);
  expect(wires(["k"], "k", [])).toEqual([]);
});
test("un lien suit les arêtes, relie ses deux cubes et ne traverse aucun autre", () => {
  for (const W of [560, 640, 900]) for (const n of [2, 5, 10]) {
    const list = spaces(n), p = layout(list, "s0", W, height(W, n)), all = routes(wires(list.map((x) => x.k), "s0", []), p, W);
    expect(all.length).toBe(wires(list.map((x) => x.k), "s0", []).length);
    for (const w of all) {
      const a = p.find((x) => x.k === w.a)!, b = p.find((x) => x.k === w.b)!, end = w.path[w.path.length - 1]!;
      expect(Math.hypot(w.path[0]!.x - a.x, w.path[0]!.y - a.y) < a.s * 1.3 && Math.hypot(end.x - b.x, end.y - b.y) < b.s * 1.3, `${W} ${n} ${w.a}${w.b}`).toBe(true);
      for (const q of walk(w.path)) expect(q.x > 0 && q.x < W, `${W} ${n} ${w.a}${w.b} sort du cadre`).toBe(true);
      for (const q of walk(w.path)) for (const c of p) if (c !== a && c !== b) expect(Math.abs(q.x - c.x) / 2 + Math.abs(q.y - c.y) > c.s * 0.8 || Math.abs(q.x - c.x) > c.s, `${W} ${n} ${w.a}${w.b} sur ${c.k}`).toBe(true);
    }
  }
  expect(letters(640, 10)).toBeGreaterThanOrEqual(18);
  expect(along([{ x: 0, y: 0 }, { x: 10, y: 0 }, { x: 10, y: 10 }], 0.75)).toEqual({ x: 10, y: 5, turn: 90 });
});
test("une mission interne reste dans son cube, une mission à deux Spaces passe entre eux", () => {
  const p = layout(spaces(2), "s0", 700, 470), home = p[1]!, path = routes(wires(["s0", "s1"], "s0", [{ from: "s0", to: "s1" }]), p)[0]!.path;
  const inside = Array.from({ length: 9 }, (_, i) => mission({ id: i, space: "s1", task: `t${i}`, key: i ? "done" : "doing" })), dots = shown(inside, ["s0", "s1"]);
  expect(dots.length).toBe(6); // pas plus que de places
  for (const d of dots) { const q = place(d, 4, home); expect([Math.abs(q.x - home.x) + 2 * Math.abs(q.y - home.y) <= 2 * home.s, moves(d)]).toEqual([true, false]); }
  const far = (key: string, t: number) => { const m = shown([mission({ space: "s1", key, from: ["s0"] })], ["s0", "s1"])[0]!, q = place(m, t, home, path); return Math.hypot(q.x - home.x, q.y - home.y); };
  expect([far("doing", 2) < far("doing", 1), far("done", 3) < far("done", 1), far("wait", 3) === far("wait", 1)]).toEqual([true, true, true]);
});
