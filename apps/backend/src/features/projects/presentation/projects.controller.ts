import { Body, Controller, Get, HttpException, Inject, Param, Post } from '@nestjs/common';
import { z } from 'zod';
import { DomainError } from '../../../shared/errors/DomainError';
import { ProjectUseCases } from '../application/use-cases/ProjectUseCases';
import { SPACE_TYPES } from '../domain/Project';

const CreateProject = z.object({ name: z.string().min(1).max(80), description: z.string().max(280).optional() });
const AddSpace = z.object({ name: z.string().min(1).max(80), type: z.enum(SPACE_TYPES) });

// Traduit les erreurs métier en HTTP à la frontière.
async function http<T>(fn: () => Promise<T>): Promise<T> {
  try { return await fn(); } catch (e) {
    if (e instanceof DomainError) throw new HttpException(e.message, e.code === 'NOT_FOUND' ? 404 : 400);
    throw e;
  }
}
function parse<T>(schema: z.ZodType<T>, body: unknown): T {
  const r = schema.safeParse(body);
  if (!r.success) throw new HttpException(r.error.issues.map((i) => i.message).join(', '), 400);
  return r.data;
}

@Controller('projects')
export class ProjectsController {
  constructor(@Inject(ProjectUseCases) private readonly useCases: ProjectUseCases) {}

  @Get() list() { return this.useCases.list(); }
  @Get(':id') get(@Param('id') id: string) { return http(() => this.useCases.get(id)); }
  @Post() create(@Body() body: unknown) {
    const b = parse(CreateProject, body);
    return http(() => this.useCases.create(b.name, b.description));
  }
  @Post(':id/spaces') addSpace(@Param('id') id: string, @Body() body: unknown) {
    const b = parse(AddSpace, body);
    return http(() => this.useCases.addSpace(id, b.name, b.type));
  }
}
