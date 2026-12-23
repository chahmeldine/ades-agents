// L'interface n'est servie qu'à une personne connectée.
export default defineEventHandler(async (event) => {
  if (!/^\/app(\/|\?|$)/.test(event.path)) return;
  await authReady();
  if (!(await auth.api.getSession({ headers: event.headers }))) return sendRedirect(event, "/connexion", 302);
});
