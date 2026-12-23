import { DomainError } from '../../../shared/errors/DomainError';

// Types de Space ouverts en V1 ; les autres sont affichés désactivés côté front.
export const SPACE_TYPES = ['write', 'graphic'] as const;
export type SpaceType = (typeof SPACE_TYPES)[number];

export interface Space {
  id: string;
  name: string;
  type: SpaceType;
}

export interface Project {
  id: string;
  name: string;
  description: string;
  spaces: Space[];
  updatedAt: string;
}

export function newProject(id: string, name: string, description: string, now: Date): Project {
  const clean = name.trim();
  if (!clean) throw new DomainError('INVALID', 'Le nom du projet est requis');
  return { id, name: clean, description: description.trim(), spaces: [], updatedAt: now.toISOString() };
}

export function addSpace(project: Project, id: string, name: string, type: SpaceType, now: Date): Project {
  const clean = name.trim();
  if (!clean) throw new DomainError('INVALID', 'Le nom du Space est requis');
  if (!SPACE_TYPES.includes(type)) throw new DomainError('INVALID', `Type de Space non disponible : ${type}`);
  return { ...project, spaces: [...project.spaces, { id, name: clean, type }], updatedAt: now.toISOString() };
}
