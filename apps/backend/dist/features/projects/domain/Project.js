"use strict";
Object.defineProperty(exports, "__esModule", { value: true });
exports.SPACE_TYPES = void 0;
exports.newProject = newProject;
exports.addSpace = addSpace;
const DomainError_1 = require("../../../shared/errors/DomainError");
// Types de Space ouverts en V1 ; les autres sont affichés désactivés côté front.
exports.SPACE_TYPES = ['write', 'graphic'];
function newProject(id, name, description, now) {
    const clean = name.trim();
    if (!clean)
        throw new DomainError_1.DomainError('INVALID', 'Le nom du projet est requis');
    return { id, name: clean, description: description.trim(), spaces: [], updatedAt: now.toISOString() };
}
function addSpace(project, id, name, type, now) {
    const clean = name.trim();
    if (!clean)
        throw new DomainError_1.DomainError('INVALID', 'Le nom du Space est requis');
    if (!exports.SPACE_TYPES.includes(type))
        throw new DomainError_1.DomainError('INVALID', `Type de Space non disponible : ${type}`);
    return { ...project, spaces: [...project.spaces, { id, name: clean, type }], updatedAt: now.toISOString() };
}
//# sourceMappingURL=Project.js.map