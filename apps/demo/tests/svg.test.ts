import { createSvgEditor } from "@grida/svg-editor";
import { parseFragment } from "parse5";
import { describe, expect, it } from "vitest";
import { apply, flaw, looseStyle, toHex, type El } from "../components/editors/svg";

// Le fichier lu comme un navigateur le lit, sans navigateur.
const wrap = (n: any): El => ({ localName: n.tagName, namespaceURI: n.namespaceURI, attributes: (n.attrs ?? []).map((a: any) => ({ name: a.prefix ? `${a.prefix}:${a.name}` : a.name, value: a.value })), children: (n.childNodes ?? []).filter((c: any) => c.tagName).map(wrap), textContent: (n.childNodes ?? []).map((c: any) => c.value ?? "").join("") });
const DIV: any = { nodeName: "div", tagName: "div", attrs: [], childNodes: [], namespaceURI: "http://www.w3.org/1999/xhtml", parentNode: null };
const check = (text: string) => flaw(wrap((parseFragment as any)(DIV, text)));
const svg = (inner: string, more = "") => `<svg xmlns="http://www.w3.org/2000/svg" xmlns:xlink="http://www.w3.org/1999/xlink" viewBox="0 0 10 10"${more}>${inner}</svg>`;

describe("fichier SVG", () => {
  it("accepte un logo, un export d'Illustrator et un fichier Inkscape", () => {
    expect(check(svg('<defs><linearGradient id="g"><stop offset="0"/></linearGradient></defs><path d="M0 0L9 9" fill="url(#g)"/><use xlink:href="#g"/>'))).toBe("");
    expect(check(`<?xml version="1.0"?>\n<!-- Adobe -->\n${svg('<style type="text/css">\n.st0{fill:#E0703A;}\n.st1,.st2{fill:none}</style><rect class="st0"/>', ' style="enable-background:new 0 0 10 10;" xml:space="preserve"')}`)).toBe("");
    expect(check(svg('<sodipodi:namedview id="b"/><image href="data:image/png;base64,AAAA"/>'))).toBe("");
  });
  it("refuse tout ce qui s'exécute ou va chercher ailleurs", () => {
    for (const bad of [svg("<script>alert(1)</script>"), svg("", ' onload="alert(1)"'), svg("<foreignObject><div/></foreignObject>"), svg("<desc><img src=x onerror=alert(1)></desc>"), svg("<img src=x onerror=alert(1)>"), svg('<a href="javascript:alert(1)"><rect/></a>'),
      svg('<a><set attributeName="href" to="javascript:alert(1)"/></a>'), svg('<animate attributeName="onclick"/>'), svg('<image href="https://exemple.fr/a.png"/>'), svg('<image href="data:image/svg+xml,a"/>'), svg('<rect fill="url(https://exemple.fr/#a)"/>'), svg('<rect style="background:url(//exemple.fr)"/>'),
      svg("<style>*{display:none}</style>"), svg("<style>.a{fill:red} button{display:none}</style>"), svg("<style>@import 'x';</style>"), svg("<style>.a{fill:url(http://x)}</style>"), `${svg("")}</div><img src=x onerror=alert(1)>`, `</div>${svg("")}<script>alert(1)</script>`, svg("</svg><img src=x onerror=alert(1)>"), svg("<title><img src=x onerror=alert(1)></title>"), svg("<style></style><img src=x onerror=alert(1)>"), svg('<image href=" javascript:alert(1)"/>'), `${svg("")}<p>après</p>`, "<p>pas un svg</p>", ""]) expect(check(bad), bad).not.toBe("");
  });
  it("garde les styles d'un fichier chez lui", () => {
    expect(looseStyle(".cls-1{fill:#fff}#a{stroke:red}")).toBe(false);
    expect(looseStyle(".a path{fill:red}")).toBe(true);
    expect(looseStyle(".a{fill:red")).toBe(true);
  });
  it("ne réécrit que ce qui change, et annule à l'identique", () => {
    const src = svg('\n  <!-- rond -->\n  <circle cx="5" cy="5" r="4" fill="#22304A"/>\n  <path   d="M0 0L9 9"/>\n'), e = createSvgEditor({ svg: src });
    expect(e.serialize()).toBe(src);
    e.commands.select(e.document.find_by_tag(e.document.root, "circle")[0]!);
    expect(apply(e, "fill", "#ff0000")).toBe(1);
    expect(e.serialize()).toBe(src.replace("#22304A", "#ff0000"));
    e.commands.undo();
    expect(e.serialize()).toBe(src);
  });
  it("colore aussi une forme colorée par une classe, et les formes d'un groupe", () => {
    const src = svg('<style>.st0{fill:#E0703A}</style><g><rect class="st0" width="4" height="4"/><rect width="2" height="2"/></g>'), e = createSvgEditor({ svg: src });
    const g = e.document.find_by_tag(e.document.root, "g")[0]!;
    e.commands.select(g);
    expect(apply(e, "fill", "#ff0000")).toBe(1);
    expect(e.serialize()).toContain('class="st0" width="4" height="4" style="fill:#ff0000"');
    expect(e.serialize()).toContain('<rect width="2" height="2" style="fill:#ff0000"/>');
    expect(e.state.selection).toEqual([g]);
    e.commands.undo();
    expect(e.serialize()).toBe(src);
  });
  it("lit une couleur de l'écran", () => { expect(toHex("rgb(34, 48, 74)")).toBe("#22304a"); expect(toHex('url("#g")')).toBe(""); expect(toHex("none")).toBe(""); });
});
