import { z } from "zod";
import { vercelRequest } from "../client.js";
import { loadVercelCredentials } from "../secrets.js";

export const setEnvVarSchema = z.object({
  key: z.string(),
  value: z.string(),
  target: z.array(z.enum(["production", "preview", "development"])).default(["production"]),
  type: z.enum(["plain", "secret", "encrypted"]).default("encrypted"),
});

export type SetEnvVarArgs = z.infer<typeof setEnvVarSchema>;

export async function runSetEnvVar(args: SetEnvVarArgs): Promise<{ id: string }> {
  const { projectId } = loadVercelCredentials();
  const data = await vercelRequest<{ id: string }>(
    `/v10/projects/${projectId}/env`,
    {
      method: "POST",
      body: JSON.stringify({
        key: args.key,
        value: args.value,
        target: args.target,
        type: args.type,
      }),
    }
  );
  return data;
}
