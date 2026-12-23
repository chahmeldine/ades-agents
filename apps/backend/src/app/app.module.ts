import { Module } from '@nestjs/common';
import { PROJECT_REPOSITORY, ProjectRepository } from '../features/projects/application/ports/ProjectRepository';
import { ProjectUseCases } from '../features/projects/application/use-cases/ProjectUseCases';
import { InMemoryProjectRepository } from '../features/projects/infrastructure/InMemoryProjectRepository';
import { ProjectsController } from '../features/projects/presentation/projects.controller';
import { HealthController } from './health.controller';

// Seul endroit où l'on assemble ports et adaptateurs.
@Module({
  controllers: [ProjectsController, HealthController],
  providers: [
    { provide: PROJECT_REPOSITORY, useClass: InMemoryProjectRepository },
    { provide: ProjectUseCases, useFactory: (repo: ProjectRepository) => new ProjectUseCases(repo), inject: [PROJECT_REPOSITORY] },
  ],
})
export class AppModule {}
