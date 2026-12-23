/** Seul point de composition du front : relie les ports à leurs adaptateurs. */
import { HttpProjectGateway } from "../../features/projects/infrastructure/HttpProjectGateway";

export interface ContainerConfig { apiUrl: string }

export function createContainer(config: ContainerConfig) {
  return { projects: new HttpProjectGateway(config.apiUrl) };
}
export type Container = ReturnType<typeof createContainer>;
