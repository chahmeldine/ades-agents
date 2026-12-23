import { Test } from '@nestjs/testing';
import request from 'supertest';
import { AppModule } from './app.module';

describe('API HTTP', () => {
  it('POST /projects puis POST /projects/:id/spaces', async () => {
    const mod = await Test.createTestingModule({ imports: [AppModule] }).compile();
    const app = mod.createNestApplication();
    await app.init();
    const created = await request(app.getHttpServer()).post('/projects').send({ name: 'Acme' }).expect(201);
    const withSpace = await request(app.getHttpServer()).post(`/projects/${created.body.id}/spaces`).send({ name: 'Doc', type: 'write' }).expect(201);
    expect(withSpace.body.spaces).toHaveLength(1);
    await request(app.getHttpServer()).post('/projects').send({ name: '' }).expect(400);
    await request(app.getHttpServer()).get('/projects/inconnu').expect(404);
    await app.close();
  });
});
