import type { Project, SpaceType } from "../domain/Project";

export interface ProjectGateway {
  list(): Promise<Project[]>;
  get(id: string): Promise<Project>;
  create(name: string, description?: string): Promise<Project>;
  addSpace(projectId: string, name: string, type: SpaceType): Promise<Project>;
}
