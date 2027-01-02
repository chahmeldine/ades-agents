import { describe, expect, it } from "vitest";
import { close, colours, copyRange, film, follow, insert, isSound, keepRange, open, place, removeRange, reverseRange, split, splitShot, starts, type Shot, type Sound } from "../components/editors/timeline";

const one: Sound[] = [{ id: 1, file: "a.wav", at: 0, from: 2, to: 12, fadeIn: 1, fadeOut: 1 }];
const places = (l: Sound[]) => l.map((c) => [c.at, c.from, c.to]);
describe("pistes de son", () => {
  it("coupe un morceau sans rien perdre, même à l'envers", () => {
    expect(places(split(one, 4))).toEqual([[0, 2, 6], [4, 6, 12]]);
    expect(split(one, 4).map((c) => [c.fadeIn, c.fadeOut])).toEqual([[1, 0], [0, 1]]);
    expect(places(split([{ ...one[0]!, reverse: true }], 4))).toEqual([[0, 8, 12], [4, 2, 8]]);
    expect(split(one, 0)).toEqual(one);
  });
  it("enlève, garde, copie et colle une sélection", () => {
    expect(places(removeRange(one, 2, 5, true))).toEqual([[0, 2, 4], [2, 7, 12]]);
    expect(places(removeRange(one, 2, 5, false))).toEqual([[0, 2, 4], [5, 7, 12]]);
    expect(places(keepRange(one, 2, 5))).toEqual([[2, 4, 7]]);
    expect(places(insert(one, 10, copyRange(one, 2, 5), 3))).toEqual([[0, 2, 12], [10, 4, 7]]);
    expect(places(insert(one, 4, copyRange(one, 0, 1), 1))).toEqual([[0, 2, 6], [4, 2, 3], [5, 6, 12]]);
  });
  it("retourne une sélection", () => {
    const two = split(one, 4);
    expect(places(reverseRange(two, 0, 10)).sort((a, b) => a[0]! - b[0]!)).toEqual([[0, 6, 12], [6, 2, 6]]);
  });
});

const shots: Shot[] = [{ id: 1, file: "a.mp4", from: 0, to: 4 }, { id: 2, file: "b.mp4", from: 1, to: 5, speed: 2, transition: { type: "fade", seconds: 5 } }, { id: 3, file: "c.png", seconds: 3 }];
describe("plans d'une vidéo", () => {
  it("les plans se suivent, la vitesse et les transitions comptent", () => {
    expect(starts(shots)).toEqual([0, 3, 5]);
    expect(film(shots)).toBe(8);
  });
  it("coupe un plan en gardant sa vitesse", () => {
    const cut = splitShot(shots, 1, 4);
    expect(cut.length).toBe(4);
    expect([cut[1]!.to, cut[2]!.from, cut[2]!.transition]).toEqual([3, 3, undefined]);
  });
  it("un titre suit son plan et part avec lui", () => {
    const title = [{ id: 9, text: "T", at: 5.5, seconds: 1, x: 0.5, y: 0.5, size: 0.1 }];
    expect(follow(title, shots, [shots[2]!, shots[0]!])[0]!.at).toBe(0.5);
    expect(follow(title, shots, shots.slice(0, 2))).toEqual([]);
  });
  it("un titre raccourcit avec ce qu'il couvre, sans passer sur le plan suivant", () => {
    const title = [{ id: 9, text: "T", at: 0, seconds: 4, x: 0.5, y: 0.5, size: 0.1 }], own = (id: number, n: number) => ({ id, file: "a.mp4", from: 0, to: n });
    const two = [own(1, 2), own(2, 2), own(3, 4)];
    expect(follow(title, two, [two[0]!, two[2]!])[0]).toMatchObject({ at: 0, seconds: 2 });
    expect(follow(title, [own(1, 4), own(3, 4)], [own(1, 1.5), own(3, 4)])[0]!.seconds).toBe(1.5);
    expect(follow(title, two, [two[0]!, two[1]!, own(7, 3), two[2]!])[0]!.seconds).toBe(4);
  });
  it("un plan se pose où on le lâche, avec un vide, ou change de place", () => {
    const own = (id: number, n: number, more = {}) => ({ id, file: "a.mp4", from: 0, to: n, ...more });
    const row = [own(1, 1), own(2, 10), own(3, 2)], see = (l: Shot[]) => l.map((c, i) => [c.id, starts(l)[i]]);
    // Vers la droite : il laisse un vide et pousse la suite ; vers la gauche : la suite ne bouge pas.
    const open2 = place(row, 1, 3, 4, 0.5);
    expect(see(open2)).toEqual([[1, 0], [2, 3], [3, 13]]);
    expect(see(place(open2, 1, 2, 3, 0.5))).toEqual([[1, 0], [2, 2], [3, 13]]);
    // Un petit plan passe derrière un long dès que le pointeur y entre un peu, et revient devant.
    const after = place(row, 0, 1, 1.6, 0.5);
    expect(see(after)).toEqual([[2, 0], [1, 10], [3, 11]]);
    expect(see(place(after, 1, 9, 9.4, 0.5))).toEqual([[1, 0], [2, 1], [3, 11]]);
    // Un vide placé plus loin reste en place.
    expect(see(place([own(1, 1), own(2, 2), own(3, 2, { gap: 4 })], 0, 1, 1.9, 0.5))).toEqual([[2, 0], [1, 2], [3, 7]]);
    // Au bout, il reste où on le lâche ; l'aimant le recolle.
    expect(see(place(row, 2, 20, 20))).toEqual([[1, 0], [2, 1], [3, 20]]);
    expect(see(place(row, 2, 11.1, 11.1, 0.5, 0.2))).toEqual([[1, 0], [2, 1], [3, 11]]);
    expect(film(open2)).toBe(15);
  });
  it("sans réglage, les couleurs ne changent pas", () => expect(colours({})).toBe("1 0 0 0 0 0 1 0 0 0 0 0 1 0 0 0 0 0 1 0"));
});

describe("fichier de montage", () => {
  const old = { size: "1280x720", clips: [{ file: "a.mp4", fade: 0.3, text: "Un" }, { file: "b.png", seconds: 2 }], music: { file: "m.mp3", volume: 0.5 }, out: "f.mp4" };
  it("reprend un ancien montage : titres et musique vont sur leur piste", () => {
    const s = open(old, (f) => (f === "a.mp4" ? 6 : 5), false);
    expect([s.clips[0]!.to, s.clips[0]!.text, s.layers[0]!.text, s.layers[0]!.seconds]).toEqual([6, undefined, "Un", 6]);
    expect(places(s.tracks[0]!.clips)).toEqual([[0, 0, 5], [5, 0, 3]]);
    const again = JSON.parse(close(s));
    expect([again.music, again.out, again.clips[0]]).toEqual([undefined, "f.mp4", { file: "a.mp4", fade: 0.3, from: 0, to: 6 }]);
  });
  it("un montage de sons devient des pistes", () => {
    const s = open({ clips: [{ file: "a.mp3", to: 2, fade: 1 }, { file: "b.mp3" }] }, () => 4, true);
    expect(places(s.tracks[0]!.clips)).toEqual([[0, 0, 2], [2, 0, 4]]);
    expect(s.clips).toEqual([]);
    expect([isSound({ clips: [] }, "Audio"), isSound(old, "Audio"), isSound(JSON.parse(close(s)), "Movie")]).toEqual([true, false, true]);
  });
});
