"use strict";
var __decorate = (this && this.__decorate) || function (decorators, target, key, desc) {
    var c = arguments.length, r = c < 3 ? target : desc === null ? desc = Object.getOwnPropertyDescriptor(target, key) : desc, d;
    if (typeof Reflect === "object" && typeof Reflect.decorate === "function") r = Reflect.decorate(decorators, target, key, desc);
    else for (var i = decorators.length - 1; i >= 0; i--) if (d = decorators[i]) r = (c < 3 ? d(r) : c > 3 ? d(target, key, r) : d(target, key)) || r;
    return c > 3 && r && Object.defineProperty(target, key, r), r;
};
Object.defineProperty(exports, "__esModule", { value: true });
exports.AppModule = void 0;
const common_1 = require("@nestjs/common");
const ProjectRepository_1 = require("../features/projects/application/ports/ProjectRepository");
const ProjectUseCases_1 = require("../features/projects/application/use-cases/ProjectUseCases");
const InMemoryProjectRepository_1 = require("../features/projects/infrastructure/InMemoryProjectRepository");
const projects_controller_1 = require("../features/projects/presentation/projects.controller");
const health_controller_1 = require("./health.controller");
// Seul endroit où l'on assemble ports et adaptateurs.
let AppModule = class AppModule {
};
exports.AppModule = AppModule;
exports.AppModule = AppModule = __decorate([
    (0, common_1.Module)({
        controllers: [projects_controller_1.ProjectsController, health_controller_1.HealthController],
        providers: [
            { provide: ProjectRepository_1.PROJECT_REPOSITORY, useClass: InMemoryProjectRepository_1.InMemoryProjectRepository },
            { provide: ProjectUseCases_1.ProjectUseCases, useFactory: (repo) => new ProjectUseCases_1.ProjectUseCases(repo), inject: [ProjectRepository_1.PROJECT_REPOSITORY] },
        ],
    })
], AppModule);
//# sourceMappingURL=app.module.js.map