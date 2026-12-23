import { randomUUID } from 'node:crypto';
import { DomainError } from '../../../../shared/errors/DomainError';
import { Project, SpaceType, addSpace, newProject } from '../../domain/Project';
import { ProjectRepository } from '../ports/ProjectRepository';

export class ProjectUseCases {
  constructor(private readonly repo: ProjectRepository, private readonly now: () => Date = () => new Date()) {}

  list(): Promise<Project[]> {
    return this.repo.list();
  }

  async get(id: string): Promise<Project> {
    const project = await this.repo.get(id);
    if (!project) throw new DomainError('NOT_FOUND', 'Projet introuvable');
    return project;
  }

  async create(name: string, description = ''): Promise<Project> {
    const project = newProject(randomUUID(), name, description, this.now());
    await this.repo.save(project);
    return project;
  }

  async addSpace(projectId: string, name: string, type: SpaceType): Promise<Project> {
    const updated = addSpace(await this.get(projectId), randomUUID(), name, type, this.now());
    await this.repo.save(updated);
    return updated;
  }
}
