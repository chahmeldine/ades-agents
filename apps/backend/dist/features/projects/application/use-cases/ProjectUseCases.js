"use strict";
Object.defineProperty(exports, "__esModule", { value: true });
exports.ProjectUseCases = void 0;
const node_crypto_1 = require("node:crypto");
const DomainError_1 = require("../../../../shared/errors/DomainError");
const Project_1 = require("../../domain/Project");
class ProjectUseCases {
    repo;
    now;
    constructor(repo, now = () => new Date()) {
        this.repo = repo;
        this.now = now;
    }
    list() {
        return this.repo.list();
    }
    async get(id) {
        const project = await this.repo.get(id);
        if (!project)
            throw new DomainError_1.DomainError('NOT_FOUND', 'Projet introuvable');
        return project;
    }
    async create(name, description = '') {
        const project = (0, Project_1.newProject)((0, node_crypto_1.randomUUID)(), name, description, this.now());
        await this.repo.save(project);
        return project;
    }
    async addSpace(projectId, name, type) {
        const updated = (0, Project_1.addSpace)(await this.get(projectId), (0, node_crypto_1.randomUUID)(), name, type, this.now());
        await this.repo.save(updated);
        return updated;
    }
}
exports.ProjectUseCases = ProjectUseCases;
//# sourceMappingURL=ProjectUseCases.js.map