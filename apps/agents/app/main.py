"""Service des agents d'Acrom. Il ne garde aucune donnée : embeddings locaux, et LiteLLM comme passerelle."""
import base64
import io
from functools import lru_cache
from typing import Literal

from fastapi import FastAPI, HTTPException
from pydantic import BaseModel, Field

app = FastAPI(title="Acrom Agents")

MODELS = {
    "text": "sentence-transformers/paraphrase-multilingual-MiniLM-L12-v2",
    "clip-text": "Qdrant/clip-ViT-B-32-text",
    "clip-image": "Qdrant/clip-ViT-B-32-vision",
}


@lru_cache(maxsize=None)
def embedder(kind: str):
    from fastembed import ImageEmbedding, TextEmbedding

    cls = ImageEmbedding if kind == "clip-image" else TextEmbedding
    return cls(MODELS[kind], cache_dir="/models")


class EmbedRequest(BaseModel):
    kind: Literal["text", "clip-text", "clip-image"]
    inputs: list[str] = Field(min_length=1, max_length=64)


@app.get("/health")
def health() -> dict[str, str]:
    return {"status": "ok"}


@app.post("/embed")
def embed(req: EmbedRequest) -> dict[str, list[list[float]]]:
    items: list = req.inputs
    if req.kind == "clip-image":
        from PIL import Image

        try:
            items = [Image.open(io.BytesIO(base64.b64decode(x))).convert("RGB") for x in req.inputs]
        except Exception as e:  # image illisible
            raise HTTPException(400, "Image illisible") from e
    return {"vectors": [v.tolist() for v in embedder(req.kind).embed(items)]}
