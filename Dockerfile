# Une seule image pour Acrom en auto-hébergé : la porte d'entrée, le lanceur et l'app (FastAPI + interface Nuxt).
FROM node:24-bookworm-slim AS web
WORKDIR /app/apps/demo
COPY apps/demo/package.json apps/demo/package-lock.json ./
COPY apps/demo/stubs ./stubs
RUN npm ci
COPY design /app/design
COPY apps/demo ./
RUN npx nuxt generate

FROM node:24-bookworm-slim AS gate
WORKDIR /app/docker/gateway
COPY docker/gateway/package.json docker/gateway/package-lock.json ./
RUN npm ci --omit=dev

# Codex : le programme d'OpenAI qui fait marcher l'abonnement ChatGPT.
FROM node:24-bookworm-slim AS codex
RUN npm install -g @openai/codex@0.175.0

FROM python:3.15-slim-bookworm
# git : chaque mission de code travaille sur sa propre branche. apt-get upgrade : applique les correctifs de sécurité
# publiés depuis la construction de l'image de base (Trivy bloque sinon, voir docs/SECURITY-TESTING.md).
RUN apt-get update && apt-get upgrade -y && apt-get install -y --no-install-recommends git ca-certificates \
 && rm -rf /var/lib/apt/lists/* \
 && useradd --create-home --uid 1000 node \
 && mkdir /data /data/home /gate && chown -R node:node /data /gate
# Node ne sert qu'à la porte d'entrée, au lanceur et à Codex. L'app elle-même est en Python.
COPY --from=codex /usr/local/bin/node /usr/local/bin/node
COPY --from=codex /usr/local/lib/node_modules/@openai /usr/local/lib/node_modules/@openai
RUN ln -s ../lib/node_modules/@openai/codex/bin/codex.js /usr/local/bin/codex
COPY apps/api/requirements.txt /tmp/requirements.txt
RUN pip install --no-cache-dir -r /tmp/requirements.txt && rm /tmp/requirements.txt
COPY docker /app/docker
COPY --from=gate /app/docker/gateway/node_modules /app/docker/gateway/node_modules
COPY apps/api/acrom /app/apps/api/acrom
COPY --from=web /app/apps/demo/.output/public /app/web
WORKDIR /app/apps/api
USER node
ENV PYTHONUNBUFFERED=1 PYTHONDONTWRITEBYTECODE=1 ACROM_WEB=/app/web ACROM_DATA=/data ACROM_WORKSPACE=/data/projets
EXPOSE 3000
CMD ["node", "/app/docker/gateway/server.mjs"]
