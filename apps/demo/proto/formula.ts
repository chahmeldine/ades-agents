// Calcule à l'écran les formules courantes d'un tableur, sans exécuter de code : un petit analyseur.
type Value = number | string;
type Cell = (row: number, col: number) => string;

const NAMES: Record<string, string> = { SOMME: "SUM", MOYENNE: "AVERAGE", NB: "COUNT", SI: "IF", ARRONDI: "ROUND" };
const num = (v: Value) => { if (typeof v === "number") return v; const n = Number(v.replace(/\s/g, "").replace(",", ".")); if (!Number.isFinite(n)) throw new Error("#VALEUR"); return n; };
const column = (letters: string) => [...letters].reduce((n, c) => n * 26 + c.charCodeAt(0) - 64, 0) - 1;

/** Ce qu'une case affiche : sa valeur, ou le résultat de sa formule. */
export function shown(rows: string[][], row: number, col: number): string {
  const cell: Cell = (r, c) => rows[r]?.[c] ?? "";
  if (!cell(row, col).startsWith("=")) return cell(row, col);
  try {
    const out = evaluate(cell, row, col, new Set());
    return typeof out === "number" ? String(Math.round(out * 1e10) / 1e10).replace(".", ",") : out;
  } catch (e) {
    return (e as Error).message.startsWith("#") ? (e as Error).message : "#ERREUR";
  }
}

function evaluate(cell: Cell, row: number, col: number, seen: Set<string>): Value {
  const text = cell(row, col);
  if (!text.startsWith("=")) { const n = Number(text.replace(/\s/g, "").replace(",", ".")); return text && Number.isFinite(n) ? n : text; }
  const at = `${row}:${col}`;
  if (seen.has(at)) throw new Error("#BOUCLE");
  seen.add(at);
  const tokens = text.slice(1).match(/"[^"]*"|\$?[A-Za-z]+\$?\d+|[A-Za-z_.]+|\d+(\.\d+)?|<=|>=|<>|[-+*/^=<>():;,&]|\S/g) ?? [];
  let i = 0;
  const peek = () => tokens[i] ?? "", take = (t?: string) => { if (t && peek() !== t) throw new Error("#ERREUR"); return tokens[i++] ?? ""; };
  const ref = (t: string) => { const m = /^\$?([A-Za-z]+)\$?(\d+)$/.exec(t); return m ? [Number(m[2]) - 1, column(m[1]!.toUpperCase())] as const : null; };

  const compare = (): Value => { let a = concat(); while (["=", "<>", "<", ">", "<=", ">="].includes(peek())) { const op = take(), b = concat(); a = Number(op === "=" ? a === b : op === "<>" ? a !== b : op === "<" ? num(a) < num(b) : op === ">" ? num(a) > num(b) : op === "<=" ? num(a) <= num(b) : num(a) >= num(b)); } return a; };
  const concat = (): Value => { let a = sum(); while (peek() === "&") { take(); a = String(a) + String(sum()); } return a; };
  const sum = (): Value => { let a = product(); while (peek() === "+" || peek() === "-") { const op = take(), b = num(product()); a = op === "+" ? num(a) + b : num(a) - b; } return a; };
  const product = (): Value => { let a = power(); while (peek() === "*" || peek() === "/") { const op = take(), b = num(power()); if (op === "/" && b === 0) throw new Error("#DIV/0"); a = op === "*" ? num(a) * b : num(a) / b; } return a; };
  const power = (): Value => { let a = unary(); while (peek() === "^") { take(); a = num(a) ** num(unary()); } return a; };
  const unary = (): Value => (peek() === "-" ? (take(), -num(unary())) : peek() === "+" ? (take(), unary()) : primary());

  // Les arguments d'une fonction : des valeurs, ou toutes les cases d'une plage.
  const args = (): Value[][] => {
    const out: Value[][] = [];
    take("(");
    while (peek() !== ")") {
      const from = ref(peek());
      if (from && tokens[i + 1] === ":") {
        i += 2;
        const to = ref(take());
        if (!to) throw new Error("#ERREUR");
        const values: Value[] = [];
        for (let r = Math.min(from[0], to[0]); r <= Math.max(from[0], to[0]) && r < 5000; r++)
          for (let c = Math.min(from[1], to[1]); c <= Math.max(from[1], to[1]) && c < 200; c++)
            if (cell(r, c) !== "") values.push(evaluate(cell, r, c, new Set(seen)));
        out.push(values);
      } else out.push([compare()]);
      if (peek() === ";" || peek() === ",") take(); else break;
    }
    take(")");
    return out;
  };

  const primary = (): Value => {
    const t = take();
    if (t === "(") { const v = compare(); take(")"); return v; }
    if (t.startsWith('"')) return t.slice(1, -1);
    if (/^\d/.test(t)) return Number(t);
    const r = ref(t);
    if (r) { const v = evaluate(cell, r[0], r[1], new Set(seen)); return v === "" ? 0 : v; }
    const name = NAMES[t.toUpperCase()] ?? t.toUpperCase();
    if (peek() !== "(") throw new Error("#NOM");
    const given = args(), numbers = () => given.flat().filter((v): v is number => typeof v === "number");
    if (name === "SUM") return numbers().reduce((a, b) => a + b, 0);
    if (name === "AVERAGE") { const n = numbers(); if (!n.length) throw new Error("#DIV/0"); return n.reduce((a, b) => a + b, 0) / n.length; }
    if (name === "MIN") return Math.min(...numbers());
    if (name === "MAX") return Math.max(...numbers());
    if (name === "COUNT") return numbers().length;
    if (name === "IF") return (num(given[0]?.[0] ?? 0) ? given[1]?.[0] : given[2]?.[0]) ?? 0;
    if (name === "ROUND") { const k = 10 ** num(given[1]?.[0] ?? 0); return Math.round(num(given[0]?.[0] ?? 0) * k) / k; }
    throw new Error("#NOM");
  };

  const out = compare();
  if (i < tokens.length) throw new Error("#ERREUR");
  return out;
}
