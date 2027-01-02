# Open source software used by ADES SYSTEM

ADES SYSTEM is built on the work of others. This page thanks them and states their licences. The full licence texts of everything included in the application (832 packages) are in [THIRD-PARTY-LICENSES.txt](THIRD-PARTY-LICENSES.txt), which also comes with the installers.

## Desktop application and its engine (Rust)

| Project | What it does here | Licence |
|---|---|---|
| [Tauri](https://github.com/tauri-apps/tauri) | the application window and the installers | MIT or Apache-2.0 |
| [tokio](https://github.com/tokio-rs/tokio), [axum](https://github.com/tokio-rs/axum) | the engine and its API | MIT |
| [SQLite](https://sqlite.org), through [rusqlite](https://github.com/rusqlite/rusqlite) | the database | public domain, MIT |
| [reqwest](https://github.com/seanmonstar/reqwest), [rustls](https://github.com/rustls/rustls) | network calls | MIT or Apache-2.0 (rustls: also ISC) |
| [lettre](https://github.com/lettre/lettre), [mail-parser](https://github.com/stalwartlabs/mail-parser) | sending and reading mail | MIT; MIT or Apache-2.0 |
| [lopdf](https://github.com/J-F-Liu/lopdf), [pdf-extract](https://github.com/jrmuizel/pdf-extract) | PDF files | MIT |
| [calamine](https://github.com/tafia/calamine), [rust_xlsxwriter](https://github.com/jmcnamara/rust_xlsxwriter) | spreadsheets | MIT; MIT or Apache-2.0 |
| [aes-gcm](https://github.com/RustCrypto/AEADs) | encryption of the local Vault | MIT or Apache-2.0 |

## Interface

| Project | Where | Licence |
|---|---|---|
| [Nuxt](https://github.com/nuxt/nuxt), [Vue](https://github.com/vuejs/core) | the whole interface | MIT |
| [TipTap](https://github.com/ueberdosis/tiptap), [ProseMirror](https://prosemirror.net) | documents, Knowledge | MIT |
| [Monaco Editor](https://github.com/microsoft/monaco-editor) | Coding | MIT |
| [Konva](https://github.com/konvajs/konva), [Paper.js](https://github.com/paperjs/paper.js) | Design, Image | MIT |
| [Grida SVG editor](https://github.com/gridaco/grida) | SVG files | MIT |
| [ag-psd](https://github.com/Agamnentzar/ag-psd) | Photoshop files | MIT |
| [Three.js](https://github.com/mrdoob/three.js) | 3D | MIT |
| [force-graph](https://github.com/vasturiano/force-graph) | the graph of Knowledge | MIT |
| [PDF.js](https://github.com/mozilla/pdf.js) | PDF viewer | Apache-2.0 |
| [mammoth](https://github.com/mwilliamson/mammoth.js) | Word files | BSD-2-Clause |
| [html-to-docx](https://github.com/TurboDocx/html-to-docx), [read-excel-file](https://gitlab.com/catamphetamine/read-excel-file), [write-excel-file](https://gitlab.com/catamphetamine/write-excel-file) | Word and Excel files | MIT |
| [markdown-it](https://github.com/markdown-it/markdown-it), [fflate](https://github.com/101arrowz/fflate), [Zod](https://github.com/colinhacks/zod) | Markdown, archives, data checks | MIT |
| [Syne](https://fonts.google.com/specimen/Syne), [DM Sans, DM Mono](https://github.com/googlefonts/dm-fonts) | fonts | OFL-1.1 |
| [Lobe Icons](https://github.com/lobehub/lobe-icons) | logos of the model providers | MIT |

## Separate programs

They are not part of ADES SYSTEM. It downloads them when they are needed, or uses the ones already on the machine, and runs them as they are.

| Project | What it does here | Licence |
|---|---|---|
| [FFmpeg](https://ffmpeg.org), packaged by [imageio-ffmpeg](https://github.com/imageio/imageio-ffmpeg) | video and audio export | GPL (package: BSD-2-Clause) |
| [Sculta](https://github.com/wrong-nebula/sculta) | 3D models from a script | MIT |
| [whisper.cpp](https://github.com/ggml-org/whisper.cpp) and the Whisper model of OpenAI | dictation | MIT |
| [cloudflared](https://github.com/cloudflare/cloudflared) | ADES Connect; you install it yourself | Apache-2.0 |

## Server version (Docker)

| Project | What it does here | Licence |
|---|---|---|
| [FastAPI](https://github.com/fastapi/fastapi), [Uvicorn](https://github.com/encode/uvicorn) | the API | MIT; BSD-3-Clause |
| [LangGraph](https://github.com/langchain-ai/langgraph) | the sequence of a mission | MIT |
| [HTTPX](https://github.com/encode/httpx), [cryptography](https://github.com/pyca/cryptography), [pypdf](https://github.com/py-pdf/pypdf), [openpyxl](https://foss.heptapod.net/openpyxl/openpyxl) | network, encryption, files | BSD-3-Clause; Apache-2.0 or BSD-3-Clause; BSD-3-Clause; MIT |
| [Better Auth](https://github.com/better-auth/better-auth) | accounts | MIT |
| [Qdrant](https://github.com/qdrant/qdrant), [FastEmbed](https://github.com/qdrant/fastembed) | search by meaning | Apache-2.0 |
| [Meilisearch](https://github.com/meilisearch/meilisearch) | search by words | MIT; some parts under BUSL-1.1 |
| [Infisical](https://github.com/Infisical/infisical) (optional) | the Vault | MIT, except its `ee/` folders |
| [Codex](https://github.com/openai/codex) | connects a ChatGPT subscription | Apache-2.0 |

## Not open source

The old Node.js server, still in the repository under `apps/demo/server`, uses the [Claude Agent SDK](https://github.com/anthropics/claude-agent-sdk-typescript) of Anthropic, under Anthropic's own terms. Neither the desktop application nor the Docker image runs it.

## Names and logos

The names and logos of model providers, browsers and services belong to their owners. They only show which service is used.

## Keeping this list up to date

After a change of dependencies: `node scripts/licences.mjs`, then complete this page.
