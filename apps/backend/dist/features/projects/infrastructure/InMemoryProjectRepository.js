"use strict";
Object.defineProperty(exports, "__esModule", { value: true });
exports.InMemoryProjectRepository = void 0;
// Remplacé par Neon (Postgres) quand la base sera branchée.
class InMemoryProjectRepository {
    items = new Map();
    async list() { return [...this.items.values()].sort((a, b) => b.updatedAt.localeCompare(a.updatedAt)); }
    async get(id) { return this.items.get(id); }
    async save(project) { this.items.set(project.id, project); }
}
exports.InMemoryProjectRepository = InMemoryProjectRepository;
//# sourceMappingURL=InMemoryProjectRepository.js.map