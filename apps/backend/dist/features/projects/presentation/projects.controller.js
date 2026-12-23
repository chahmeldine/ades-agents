"use strict";
var __decorate = (this && this.__decorate) || function (decorators, target, key, desc) {
    var c = arguments.length, r = c < 3 ? target : desc === null ? desc = Object.getOwnPropertyDescriptor(target, key) : desc, d;
    if (typeof Reflect === "object" && typeof Reflect.decorate === "function") r = Reflect.decorate(decorators, target, key, desc);
    else for (var i = decorators.length - 1; i >= 0; i--) if (d = decorators[i]) r = (c < 3 ? d(r) : c > 3 ? d(target, key, r) : d(target, key)) || r;
    return c > 3 && r && Object.defineProperty(target, key, r), r;
};
var __metadata = (this && this.__metadata) || function (k, v) {
    if (typeof Reflect === "object" && typeof Reflect.metadata === "function") return Reflect.metadata(k, v);
};
var __param = (this && this.__param) || function (paramIndex, decorator) {
    return function (target, key) { decorator(target, key, paramIndex); }
};
Object.defineProperty(exports, "__esModule", { value: true });
exports.ProjectsController = void 0;
const common_1 = require("@nestjs/common");
const zod_1 = require("zod");
const DomainError_1 = require("../../../shared/errors/DomainError");
const ProjectUseCases_1 = require("../application/use-cases/ProjectUseCases");
const Project_1 = require("../domain/Project");
const CreateProject = zod_1.z.object({ name: zod_1.z.string().min(1).max(80), description: zod_1.z.string().max(280).optional() });
const AddSpace = zod_1.z.object({ name: zod_1.z.string().min(1).max(80), type: zod_1.z.enum(Project_1.SPACE_TYPES) });
// Traduit les erreurs métier en HTTP à la frontière.
async function http(fn) {
    try {
        return await fn();
    }
    catch (e) {
        if (e instanceof DomainError_1.DomainError)
            throw new common_1.HttpException(e.message, e.code === 'NOT_FOUND' ? 404 : 400);
        throw e;
    }
}
function parse(schema, body) {
    const r = schema.safeParse(body);
    if (!r.success)
        throw new common_1.HttpException(r.error.issues.map((i) => i.message).join(', '), 400);
    return r.data;
}
let ProjectsController = class ProjectsController {
    useCases;
    constructor(useCases) {
        this.useCases = useCases;
    }
    list() { return this.useCases.list(); }
    get(id) { return http(() => this.useCases.get(id)); }
    create(body) {
        const b = parse(CreateProject, body);
        return http(() => this.useCases.create(b.name, b.description));
    }
    addSpace(id, body) {
        const b = parse(AddSpace, body);
        return http(() => this.useCases.addSpace(id, b.name, b.type));
    }
};
exports.ProjectsController = ProjectsController;
__decorate([
    (0, common_1.Get)(),
    __metadata("design:type", Function),
    __metadata("design:paramtypes", []),
    __metadata("design:returntype", void 0)
], ProjectsController.prototype, "list", null);
__decorate([
    (0, common_1.Get)(':id'),
    __param(0, (0, common_1.Param)('id')),
    __metadata("design:type", Function),
    __metadata("design:paramtypes", [String]),
    __metadata("design:returntype", void 0)
], ProjectsController.prototype, "get", null);
__decorate([
    (0, common_1.Post)(),
    __param(0, (0, common_1.Body)()),
    __metadata("design:type", Function),
    __metadata("design:paramtypes", [Object]),
    __metadata("design:returntype", void 0)
], ProjectsController.prototype, "create", null);
__decorate([
    (0, common_1.Post)(':id/spaces'),
    __param(0, (0, common_1.Param)('id')),
    __param(1, (0, common_1.Body)()),
    __metadata("design:type", Function),
    __metadata("design:paramtypes", [String, Object]),
    __metadata("design:returntype", void 0)
], ProjectsController.prototype, "addSpace", null);
exports.ProjectsController = ProjectsController = __decorate([
    (0, common_1.Controller)('projects'),
    __metadata("design:paramtypes", [ProjectUseCases_1.ProjectUseCases])
], ProjectsController);
//# sourceMappingURL=projects.controller.js.map