import { Project } from '../../domain/Project';

export interface ProjectRepository {
  list(): Promise<Project[]>;
  get(id: string): Promise<Project | undefined>;
  save(project: Project): Promise<void>;
}
export const PROJECT_REPOSITORY = Symbol('ProjectRepository');
