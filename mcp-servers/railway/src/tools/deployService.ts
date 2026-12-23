import { z } from "zod";
import { railwayQuery } from "../client.js";
import { loadRailwayCredentials } from "../secrets.js";

export const deployServiceSchema = z.object({
  /** ID du service Railway à redéployer. */
  serviceId: z.string(),
  /** ID de l'environnement (ex: production). */
  environmentId: z.string(),
});

export type DeployServiceArgs = z.infer<typeof deployServiceSchema>;

interface DeployData {
  serviceInstanceRedeploy: { id: string };
}

export async function runDeployService(args: DeployServiceArgs): Promise<{ deploymentId: string }> {
  const data = await railwayQuery<DeployData>(
    `mutation Redeploy($serviceId: String!, $environmentId: String!) {
      serviceInstanceRedeploy(serviceId: $serviceId, environmentId: $environmentId) {
        id
      }
    }`,
    { serviceId: args.serviceId, environmentId: args.environmentId }
  );
  return { deploymentId: data.serviceInstanceRedeploy.id };
}
