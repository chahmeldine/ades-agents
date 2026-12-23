// Aperçu du navigateur dans la démo : une page fixe, rien n'est lu sur le disque.
export default defineEventHandler((event) => {
  setHeader(event, "content-type", "text/html; charset=utf-8");
  return `<!doctype html><html lang="fr"><meta charset="utf-8"><body style="margin:0;padding:28px;font-family:system-ui;background:#0B0A12;color:#F4F2FA"><h1 style="color:#7B6EF6">Bienvenue</h1><p>Cette page d'exemple a été écrite par un FOURTH, puis relue par son THREE.</p></body></html>`;
});
