import { z } from "zod";
import { vercelRequest } from "../client.js";
import { loadVercelCredentials } from "../secrets.js";

export const getDeploymentsSchema = z.object({
  limit: z.number().optional().default(5),
});

export type GetDeploymentsArgs = z.infer<typeof getDeploymentsSchema>;

interface Deployment {
  uid: string;
  name: string;
  url: string;
  state: string;
  created: number;
}

export async function runGetDeployments(args: GetDeploymentsArgs): Promise<Deployment[]> {
  const { projectId } = loadVercelCredentials();
  const data = await vercelRequest<{ deployments: Deployment[] }>(
    `/v6/deployments?projectId=${projectId}&limit=${args.limit}`
  );
  return data.deployments;
}
