export default defineEventHandler(async (event) => {
  await authReady();
  return auth.handler(toWebRequest(event));
});
