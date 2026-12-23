import { ProjectUseCases } from '../application/use-cases/ProjectUseCases';
import { InMemoryProjectRepository } from '../infrastructure/InMemoryProjectRepository';

const make = () => new ProjectUseCases(new InMemoryProjectRepository());

describe('ProjectUseCases', () => {
  it('crée un projet puis y ajoute les Spaces Write et Graphic', async () => {
    const uc = make();
    const p = await uc.create('Orbite', 'Mon projet');
    await uc.addSpace(p.id, 'Cahier des charges', 'write');
    const after = await uc.addSpace(p.id, 'Identité visuelle', 'graphic');
    expect(after.spaces.map((s) => s.type)).toEqual(['write', 'graphic']);
    expect(await uc.list()).toHaveLength(1);
  });
  it('refuse un nom vide, un type hors V1 et un projet inconnu', async () => {
    const uc = make();
    await expect(uc.create('  ')).rejects.toThrow();
    const p = await uc.create('X');
    await expect(uc.addSpace(p.id, 'Code', 'coding' as never)).rejects.toThrow();
    await expect(uc.get('nope')).rejects.toThrow('introuvable');
  });
});
