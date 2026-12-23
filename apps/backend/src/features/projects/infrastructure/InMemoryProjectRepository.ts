import { Project } from '../domain/Project';
import { ProjectRepository } from '../application/ports/ProjectRepository';

// Remplacé par Neon (Postgres) quand la base sera branchée.
export class InMemoryProjectRepository implements ProjectRepository {
  private readonly items = new Map<string, Project>();
  async list() { return [...this.items.values()].sort((a, b) => b.updatedAt.localeCompare(a.updatedAt)); }
  async get(id: string) { return this.items.get(id); }
  async save(project: Project) { this.items.set(project.id, project); }
}
