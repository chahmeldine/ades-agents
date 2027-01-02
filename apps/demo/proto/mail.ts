// Ce que la messagerie calcule sur un message, sans écran : répondre, à qui, avec quelle signature.
export type Letter = { from: string; date: string; to: string; cc: string; subject: string; body: string };

export const address = (who: string) => (/<([^>]+)>/.exec(who)?.[1] ?? who).trim();
export const addresses = (list: string) => list.split(/[,;]/).map(address).filter(Boolean);
/** La première ligne de ce que l'on cite : ce qui est au-dessus est à toi. */
const QUOTE = /^(Le .* a écrit :|----- .* -----)$/m;

export function quoted(d: Letter) {
  const day = /^(\d{4})-(\d\d)-(\d\d)/.exec(d.date);
  return `${day ? `Le ${day[3]}/${day[2]}/${day[1]}` : "Le message précédent"}, ${d.from || d.to} a écrit :\n${d.body.split("\n").map((l) => (l.startsWith(">") ? `>${l}` : `> ${l}`)).join("\n")}`;
}

/** Le message avec cette signature : elle remplace l'ancienne, et se place avant ce qui est cité. */
export function signed(body: string, next: string, before = "") {
  const at = QUOTE.exec(body)?.index ?? body.length;
  let mine = body.slice(0, at).trimEnd();
  const rest = body.slice(at);
  if (before.trim() && mine.endsWith(before.trim())) mine = mine.slice(0, -before.trim().length).trimEnd();
  const top = next.trim() ? `${mine}\n\n${next.trim()}` : mine;
  return rest ? `${top || "\n"}\n\n${rest}` : top;
}

/** « Répondre à tous » : l'expéditeur, puis les autres en copie, sans toi et sans doublon. */
export function everyone(d: Letter, me: string) {
  const to = address(d.from), seen = new Set([to.toLowerCase(), me.trim().toLowerCase()]);
  const cc = [...addresses(d.to), ...addresses(d.cc)].filter((a) => !seen.has(a.toLowerCase()) && seen.add(a.toLowerCase()));
  return { to, cc: cc.join(", ") };
}
